// Build identity shown in Settings > About, like the Android "Version {version} ({commit}, {date})".
// Vite replaces the three globals at build time (`define` in vite.config.ts).

declare const __GS_VERSION__: string;
declare const __GS_GIT_COMMIT__: string;
declare const __GS_GIT_COMMIT_TIME__: string;

/** Where users find the source of this software (AGPL-3.0 §13). A fork points this at its own. */
export const SOURCE_URL = "https://github.com/ditschi/GuardedSleep";

export interface BuildInfoParts {
  version: string;
  commit: string;
  date: string;
}

/** Short commit hash (8 characters, as on Android) and the date part of the commit time. */
export function buildInfoParts(
  version: string,
  commit: string,
  commitTime: string,
): BuildInfoParts {
  const time = commitTime.trim();
  return {
    version,
    commit: commit.trim().slice(0, 8) || "unknown",
    // ISO 8601 ("2026-12-10T08:15:00+01:00") and "2026-12-10 08:15 UTC" both start with the date.
    date: /^\d{4}-\d{2}-\d{2}/.exec(time)?.[0] ?? (time || "unknown"),
  };
}

/** `versionName` of apps/android/version.properties, the one product version (AGENTS.md section 8). */
export function versionNameOf(properties: string): string | null {
  return /^versionName\s*=\s*(\S+)\s*$/m.exec(properties)?.[1] ?? null;
}

export function currentBuildInfo(): BuildInfoParts {
  return buildInfoParts(__GS_VERSION__, __GS_GIT_COMMIT__, __GS_GIT_COMMIT_TIME__);
}
