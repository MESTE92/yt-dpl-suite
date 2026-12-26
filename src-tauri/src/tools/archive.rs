//! Holt einzelne Programme aus Archiven.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use super::platform::Platform;
use super::release::Packaging;

/// Kein Hilfsprogramm ist entpackt größer. Schützt vor präparierten Archiven.
const MAX_PROGRAM_BYTES: u64 = 600 * 1024 * 1024;

/// Obergrenze für alle Dateien eines Programmordners zusammen.
const MAX_FOLDER_ENTRIES: usize = 5_000;

/// Entpackt nur die gesuchten Programme unter festen Namen in den Zielordner.
pub fn extract_programs(
    archive_path: &Path,
    packaging: Packaging,
    programs: &[&str],
    target_folder: &Path,
    platform: Platform,
) -> io::Result<()> {
    if let Packaging::ProgramFolder {
        archive_program,
        companion_folder,
    } = packaging
    {
        let program_name =
            platform.program_file_name(programs.first().copied().unwrap_or_default());
        return extract_program_folder(
            archive_path,
            archive_program,
            companion_folder,
            &program_name,
            target_folder,
        );
    }
    let mut missing: Vec<String> = programs
        .iter()
        .map(|program| platform.program_file_name(program))
        .collect();
    // Der Pfad im Archiv wird nie übernommen, nur der bekannte Dateiname.
    let mut store_if_wanted = |entry_path: &Path, content: &mut dyn Read| -> io::Result<()> {
        let entry_name = entry_path.file_name().and_then(|name| name.to_str());
        let Some(index) = missing
            .iter()
            .position(|wanted| Some(wanted.as_str()) == entry_name)
        else {
            return Ok(());
        };
        let file_name = missing.swap_remove(index);
        write_limited(content, &target_folder.join(file_name))
    };

    match packaging {
        Packaging::PlainProgram => {
            let program_name = Path::new(programs.first().copied().unwrap_or_default());
            let file_name = platform.program_file_name(&program_name.to_string_lossy());
            store_if_wanted(Path::new(&file_name), &mut File::open(archive_path)?)?;
        }
        Packaging::Zip => {
            let mut archive =
                zip::ZipArchive::new(File::open(archive_path)?).map_err(io::Error::other)?;
            for index in 0..archive.len() {
                let mut entry = archive.by_index(index).map_err(io::Error::other)?;
                if entry.is_file() {
                    let entry_path = entry.name().map_err(io::Error::other)?.replace('\\', "/");
                    store_if_wanted(Path::new(&entry_path), &mut entry)?;
                }
            }
        }
        Packaging::TarXz => read_tar_xz(archive_path, &mut store_if_wanted)?,
        Packaging::ProgramFolder { .. } => {}
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "Im Archiv fehlt: {}",
            missing.join(", ")
        )))
    }
}

/// Entpackt ein Programm samt Zusatzordner. Alles andere im Archiv wird ignoriert.
fn extract_program_folder(
    archive_path: &Path,
    archive_program: &str,
    companion_folder: &str,
    program_name: &str,
    target_folder: &Path,
) -> io::Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(archive_path)?).map_err(io::Error::other)?;
    if archive.len() > MAX_FOLDER_ENTRIES {
        return Err(io::Error::other("Das Archiv enthält zu viele Dateien"));
    }
    let mut has_program = false;
    let mut remaining_bytes = MAX_PROGRAM_BYTES;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(io::Error::other)?;
        // Liefert nur Pfade, die den Zielordner nicht verlassen können.
        let safe_path = entry.enclosed_name();
        let Some(entry_path) = safe_path.filter(|_| entry.is_file()) else {
            continue;
        };
        let target = if entry_path == Path::new(archive_program) {
            has_program = true;
            target_folder.join(program_name)
        } else if entry_path.starts_with(companion_folder) {
            target_folder.join(&entry_path)
        } else {
            continue;
        };
        if let Some(parent_folder) = target.parent() {
            fs::create_dir_all(parent_folder)?;
        }
        remaining_bytes = remaining_bytes
            .checked_sub(entry.size())
            .ok_or_else(|| io::Error::other("Das Archiv ist größer als erlaubt"))?;
        write_limited(&mut entry, &target)?;
    }
    if has_program {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "Im Archiv fehlt: {archive_program}"
        )))
    }
}

type EntryHandler<'a> = &'a mut dyn FnMut(&Path, &mut dyn Read) -> io::Result<()>;

/// Nur die Linux-Builds von ffmpeg sind so verpackt.
#[cfg(target_os = "linux")]
fn read_tar_xz(archive_path: &Path, handle_entry: EntryHandler) -> io::Result<()> {
    let decoder = liblzma::read::XzDecoder::new(File::open(archive_path)?);
    for entry in tar::Archive::new(decoder).entries()? {
        let mut entry = entry?;
        if entry.header().entry_type().is_file() {
            let entry_path = entry.path()?.into_owned();
            handle_entry(&entry_path, &mut entry)?;
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn read_tar_xz(_archive_path: &Path, _handle_entry: EntryHandler) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

fn write_limited(content: &mut dyn Read, target: &Path) -> io::Result<()> {
    let written = io::copy(
        &mut content.take(MAX_PROGRAM_BYTES + 1),
        &mut File::create(target)?,
    )?;
    if written > MAX_PROGRAM_BYTES {
        return Err(io::Error::other("Das Programm ist größer als erlaubt"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::zip_with;

    #[test]
    fn extracts_only_the_wanted_programs() {
        let folder = tempfile::tempdir().unwrap();
        let archive_path = folder.path().join("archiv.zip");
        let platform = Platform::current();
        let ffmpeg_entry = format!("build/bin/{}", platform.program_file_name("ffmpeg"));
        std::fs::write(
            &archive_path,
            zip_with(&[("build/README.txt", b"text"), (&ffmpeg_entry, b"programm")]),
        )
        .unwrap();
        let target = tempfile::tempdir().unwrap();
        extract_programs(
            &archive_path,
            Packaging::Zip,
            &["ffmpeg"],
            target.path(),
            platform,
        )
        .unwrap();
        let program = target.path().join(platform.program_file_name("ffmpeg"));
        assert_eq!(std::fs::read(program).unwrap(), b"programm");
        assert_eq!(std::fs::read_dir(target.path()).unwrap().count(), 1);
    }

    #[test]
    fn paths_in_the_archive_cannot_leave_the_target_folder() {
        let folder = tempfile::tempdir().unwrap();
        let archive_path = folder.path().join("archiv.zip");
        let platform = Platform::current();
        let evil_entry = format!("../../{}", platform.program_file_name("deno"));
        std::fs::write(&archive_path, zip_with(&[(&evil_entry, b"x")])).unwrap();
        let target = folder.path().join("a").join("b").join("ziel");
        std::fs::create_dir_all(&target).unwrap();
        extract_programs(&archive_path, Packaging::Zip, &["deno"], &target, platform).unwrap();
        assert!(target.join(platform.program_file_name("deno")).exists());
        assert!(
            !folder
                .path()
                .join("a")
                .join(platform.program_file_name("deno"))
                .exists()
        );
    }

    #[test]
    fn incomplete_archive_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        let archive_path = folder.path().join("archiv.zip");
        std::fs::write(&archive_path, zip_with(&[("liesmich", b"x")])).unwrap();
        let result = extract_programs(
            &archive_path,
            Packaging::Zip,
            &["ffmpeg", "ffprobe"],
            folder.path(),
            Platform::current(),
        );
        assert!(result.unwrap_err().to_string().contains("ffprobe"));
    }

    #[test]
    fn program_folder_keeps_its_companion_files_and_nothing_else() {
        let folder = tempfile::tempdir().unwrap();
        let archive_path = folder.path().join("archiv.zip");
        let content = zip_with(&[
            ("yt-dlp_macos", b"programm"),
            ("_internal/base/lib.so", b"bibliothek"),
            ("anderes.txt", b"x"),
            ("_internal/../../ausbruch", b"x"),
        ]);
        std::fs::write(&archive_path, content).unwrap();
        let target = folder.path().join("a").join("ziel");
        std::fs::create_dir_all(&target).unwrap();
        let packaging = Packaging::ProgramFolder {
            archive_program: "yt-dlp_macos",
            companion_folder: "_internal",
        };
        extract_programs(
            &archive_path,
            packaging,
            &["yt-dlp"],
            &target,
            Platform::current(),
        )
        .unwrap();
        let program = target.join(Platform::current().program_file_name("yt-dlp"));
        assert_eq!(std::fs::read(program).unwrap(), b"programm");
        let library = target.join("_internal").join("base").join("lib.so");
        assert_eq!(std::fs::read(library).unwrap(), b"bibliothek");
        assert!(!target.join("anderes.txt").exists());
        assert!(!folder.path().join("a").join("ausbruch").exists());
        assert!(!folder.path().join("ausbruch").exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_linux_archives() {
        use std::io::Write;
        let folder = tempfile::tempdir().unwrap();
        let archive_path = folder.path().join("archiv.tar.xz");
        let mut tar_builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_size(8);
        header.set_mode(0o755);
        header.set_cksum();
        tar_builder
            .append_data(&mut header, "build/bin/ffmpeg", &b"programm"[..])
            .unwrap();
        let mut encoder = liblzma::write::XzEncoder::new(File::create(&archive_path).unwrap(), 1);
        encoder
            .write_all(&tar_builder.into_inner().unwrap())
            .unwrap();
        encoder.finish().unwrap();
        extract_programs(
            &archive_path,
            Packaging::TarXz,
            &["ffmpeg"],
            folder.path(),
            Platform::current(),
        )
        .unwrap();
        assert_eq!(
            std::fs::read(folder.path().join("ffmpeg")).unwrap(),
            b"programm"
        );
    }
}
