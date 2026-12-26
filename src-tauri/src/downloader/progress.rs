//! Liest die Fortschrittszeilen von yt-dlp und rechnet sie in einen Balken um.

use serde::Deserialize;

pub const PROGRESS_PREFIX: &str = "@@PROGRESS|";
pub const PASSES_PREFIX: &str = "@@PASSES|";
pub const POSTPROCESS_PREFIX: &str = "@@POSTPROCESS|";
pub const FINISHED_PREFIX: &str = "@@FINISHED|";

/// 100 % erscheint erst, wenn die Datei wirklich im Zielordner liegt.
const MAX_PERCENT_WHILE_RUNNING: f64 = 99.0;

/// Eine erkannte Statuszeile von yt-dlp.
#[derive(Debug, Clone, PartialEq)]
pub enum StatusLine {
    /// Liste der Durchläufe, zum Beispiel erst Bild und dann Ton.
    Passes(Vec<DownloadPass>),
    Progress {
        format_id: String,
        downloaded_bytes: f64,
        total_bytes: Option<f64>,
    },
    Postprocessing,
    /// Name der fertigen Datei im Arbeitsordner, ohne Pfad.
    Finished(String),
}

/// Ein Durchlauf mit seiner erwarteten Größe.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DownloadPass {
    pub format_id: String,
    pub filesize: Option<f64>,
    pub filesize_approx: Option<f64>,
}

impl StatusLine {
    /// Erkennt nur Zeilen mit unserem Präfix, alles andere wird ignoriert.
    pub fn parse(line: &str) -> Option<Self> {
        if let Some(rest) = line.strip_prefix(PROGRESS_PREFIX) {
            return Self::parse_progress(rest);
        }
        if let Some(rest) = line.strip_prefix(PASSES_PREFIX) {
            return Some(Self::Passes(serde_json::from_str(rest).unwrap_or_default()));
        }
        if line.starts_with(POSTPROCESS_PREFIX) {
            return Some(Self::Postprocessing);
        }
        let file_path = line.strip_prefix(FINISHED_PREFIX)?;
        let file_name = file_path.rsplit(['/', '\\']).next()?;
        (!file_name.is_empty()).then(|| Self::Finished(file_name.to_owned()))
    }

    /// Zerlegt `status|geladen|gesamt|geschätzt|format`.
    fn parse_progress(fields: &str) -> Option<Self> {
        let mut parts = fields.splitn(5, '|');
        let _status = parts.next()?;
        let downloaded_bytes = parse_number(parts.next()?)?;
        let exact_total = parse_number(parts.next()?);
        let estimated_total = parse_number(parts.next()?);
        Some(Self::Progress {
            downloaded_bytes,
            total_bytes: exact_total.or(estimated_total),
            format_id: parts.next()?.to_owned(),
        })
    }
}

/// yt-dlp schreibt `NA`, wenn ein Wert unbekannt ist.
fn parse_number(text: &str) -> Option<f64> {
    text.parse()
        .ok()
        .filter(|number: &f64| number.is_finite() && *number >= 0.0)
}

/// Fasst mehrere Durchläufe zu einem Balken zusammen, der nie zurückspringt.
#[derive(Debug)]
pub struct ProgressTracker {
    passes: Vec<DownloadPass>,
    highest_percent: f64,
}

impl ProgressTracker {
    /// Beginnt beim bisherigen Stand, zum Beispiel nach einer Pause.
    pub fn starting_at(percent: f64) -> Self {
        Self {
            passes: Vec::new(),
            highest_percent: percent.clamp(0.0, MAX_PERCENT_WHILE_RUNNING),
        }
    }

    /// Verarbeitet eine Zeile und liefert den Gesamtfortschritt in Prozent.
    pub fn update(&mut self, line: &StatusLine) -> f64 {
        match line {
            StatusLine::Passes(passes) => self.passes = passes.clone(),
            StatusLine::Progress {
                format_id,
                downloaded_bytes,
                total_bytes: Some(total_bytes),
            } if *total_bytes > 0.0 => {
                let pass_fraction = (downloaded_bytes / total_bytes).clamp(0.0, 1.0);
                let percent = self.overall_fraction(format_id, pass_fraction) * 100.0;
                self.raise_to(percent);
            }
            StatusLine::Progress { .. } => {}
            StatusLine::Postprocessing | StatusLine::Finished(_) => {
                self.raise_to(MAX_PERCENT_WHILE_RUNNING);
            }
        }
        self.highest_percent
    }

    fn raise_to(&mut self, percent: f64) {
        self.highest_percent = self
            .highest_percent
            .max(percent.min(MAX_PERCENT_WHILE_RUNNING));
    }

    /// Gewichtet jeden Durchlauf nach seiner Größe.
    fn overall_fraction(&self, format_id: &str, pass_fraction: f64) -> f64 {
        let Some(current_index) = self
            .passes
            .iter()
            .position(|pass| pass.format_id == format_id)
        else {
            return pass_fraction;
        };
        let weights = self.pass_weights();
        let finished_weight: f64 = weights[..current_index].iter().sum();
        let total_weight: f64 = weights.iter().sum();
        (finished_weight + weights[current_index] * pass_fraction) / total_weight
    }

    /// Ohne vollständige Größenangaben zählt jeder Durchlauf gleich viel.
    fn pass_weights(&self) -> Vec<f64> {
        let sizes: Option<Vec<f64>> = self
            .passes
            .iter()
            .map(|pass| {
                pass.filesize
                    .or(pass.filesize_approx)
                    .filter(|size| *size > 0.0)
            })
            .collect();
        sizes.unwrap_or_else(|| vec![1.0; self.passes.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Schickt Zeilen durch den Zähler und sammelt die Prozentwerte.
    fn percentages(tracker: &mut ProgressTracker, lines: &[&str]) -> Vec<f64> {
        lines
            .iter()
            .filter_map(|line| StatusLine::parse(line))
            .map(|line| tracker.update(&line).round())
            .collect()
    }

    const TWO_PASSES: &str = r#"@@PASSES|[{"format_id": "137", "filesize": 900, "filesize_approx": 900}, {"format_id": "140", "filesize": null, "filesize_approx": 100}]"#;

    #[test]
    fn two_passes_become_one_steady_bar() {
        let mut tracker = ProgressTracker::starting_at(0.0);
        let steps = percentages(
            &mut tracker,
            &[
                TWO_PASSES,
                "@@PROGRESS|downloading|450|900|NA|137",
                "@@PROGRESS|finished|900|900|NA|137",
                "@@PROGRESS|downloading|10|100|NA|140",
                "@@PROGRESS|finished|100|100|NA|140",
                "@@POSTPROCESS|started",
            ],
        );
        assert_eq!(steps, vec![0.0, 45.0, 90.0, 91.0, 99.0, 99.0]);
    }

    #[test]
    fn unknown_sizes_split_the_bar_evenly() {
        let mut tracker = ProgressTracker::starting_at(0.0);
        let steps = percentages(
            &mut tracker,
            &[
                r#"@@PASSES|[{"format_id":"a","filesize":null,"filesize_approx":null},{"format_id":"b","filesize":5,"filesize_approx":5}]"#,
                "@@PROGRESS|downloading|50|NA|100.0|a",
                "@@PROGRESS|downloading|50|100|NA|b",
            ],
        );
        assert_eq!(steps, vec![0.0, 25.0, 75.0]);
    }

    #[test]
    fn single_file_works_without_a_pass_list() {
        for pass_line in ["@@PASSES|[]", "@@PASSES|NA", "@@PASSES|null"] {
            let mut tracker = ProgressTracker::starting_at(0.0);
            let steps = percentages(
                &mut tracker,
                &[pass_line, "@@PROGRESS|downloading|30|100|NA|251"],
            );
            assert_eq!(steps, vec![0.0, 30.0]);
        }
    }

    #[test]
    fn bar_never_moves_backwards_after_a_pause() {
        let mut tracker = ProgressTracker::starting_at(60.0);
        let steps = percentages(
            &mut tracker,
            &[
                "@@PROGRESS|downloading|1|100|NA|251",
                "@@PROGRESS|downloading|70|100|NA|251",
            ],
        );
        assert_eq!(steps, vec![60.0, 70.0]);
    }

    #[test]
    fn missing_total_keeps_the_current_value() {
        let mut tracker = ProgressTracker::starting_at(12.0);
        let steps = percentages(&mut tracker, &["@@PROGRESS|downloading|500|NA|NA|0"]);
        assert_eq!(steps, vec![12.0]);
    }

    #[test]
    fn foreign_lines_are_ignored() {
        for line in ["", "[download] 50%", "@@PROGRESS|kaputt", "@@FINISHED|"] {
            assert_eq!(StatusLine::parse(line), None, "Zeile: {line:?}");
        }
    }

    #[test]
    fn finished_line_contains_only_the_file_name() {
        for path in ["/tmp/Ö/media.mp4", "C:\\Temp\\media.mp4", "media.mp4"] {
            assert_eq!(
                StatusLine::parse(&format!("@@FINISHED|{path}")),
                Some(StatusLine::Finished("media.mp4".into()))
            );
        }
    }
}
