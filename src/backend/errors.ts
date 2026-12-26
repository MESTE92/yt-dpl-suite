import type { ErrorCode } from "./types";

const KNOWN_CODES: readonly ErrorCode[] = [
  "connectionLost",
  "videoUnavailable",
  "accessDenied",
  "siteNotSupported",
  "liveStream",
  "diskFull",
  "folderNotWritable",
  "toolProblem",
  "invalidLink",
  "toolsMissing",
  "entryNotFound",
  "fileMissing",
  "folderNotApproved",
  "openFailed",
  "storage",
];

/** Macht aus jedem Fehler einen bekannten Code, sonst „unknown“. */
export function toErrorCode(error: unknown): ErrorCode {
  return KNOWN_CODES.find((code) => code === error) ?? "unknown";
}
