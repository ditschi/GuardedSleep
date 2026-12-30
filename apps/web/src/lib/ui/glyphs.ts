/** Icon paths on a 24x24 grid, drawn with a 2 px round stroke (see `.gs-glyph`). */
export const GLYPHS = {
  check: "M5 12l5 5L20 7",
  edit: "M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4",
  trash: "M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13M10 11v6M14 11v6",
  link: "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
  linkOff:
    "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1M4 4l16 16",
  refresh: "M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7",
  alert:
    "M12 9v4M12 17h.01M10.3 4.3L2.5 18a2 2 0 0 0 1.7 3h15.6a2 2 0 0 0 1.7-3L13.7 4.3a2 2 0 0 0-3.4 0z",
  pause: "M8 5v14M16 5v14",
  pauseZ: "M4 6h6L4 14h6M13 10h7l-7 8h7",
  info: "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20zM12 16v-4M12 8h.01",
  close: "M6 6l12 12M18 6L6 18",
  battery: "M3 8h15v8H3zM18 11h3v2h-3",
  mic: "M12 15a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v6a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4",
  back: "M15 5l-7 7 7 7",
  settings:
    "M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
  copy: "M9 9h10v10H9zM5 15V5h10",
  sun: "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
  // Night mode (moon with stars) and the black screen cover are two jobs with two icons.
  night:
    "M15 15.5a6.5 6.5 0 0 1-8.5-8.5 7.5 7.5 0 1 0 8.5 8.5zM17.5 3.5v3M16 5h3M20.5 9v2M19.5 10h2",
  cover: "M4 6h16v12H4z",
  moon: "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z",
  bell: "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.9 1.9 0 0 0 3.4 0",
  camera: "M4 8h3l2-3h6l2 3h3v11H4zM12 17a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z",
  lock: "M5 11h14v10H5zM8 11V7a4 4 0 0 1 8 0v4",
  headphones: "M4 14v-2a8 8 0 0 1 16 0v2M4 14h3v6H4zM17 14h3v6h-3z",
  more: "M5 12h.01M12 12h.01M19 12h.01",
  // The language row: a circle, one meridian ellipse and the equator.
  globe:
    "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 3c2.5 2.4 3.8 5.5 3.8 9s-1.3 6.6-3.8 9c-2.5-2.4-3.8-5.5-3.8-9s1.3-6.6 3.8-9zM3 12h18",
  shield: "M12 3L4.5 6v5.5c0 4.6 3.2 8.2 7.5 9.5 4.3-1.3 7.5-4.9 7.5-9.5V6z",
  stop: "M7 7h10v10H7z",
  bolt: "M13 2L4 14h7l-1 8 9-12h-7z",
  sound: "M4 10v4h4l5 4V6L8 10zM16 9a4 4 0 0 1 0 6",
} as const;

export type GlyphName = keyof typeof GLYPHS;

/** The tones shared by the status bar, chip and banner. */
/** `info` is the blue of the status bar at level 0; `warn` is the text-level orange of chips and banners. */
export type Tone = "neutral" | "ok" | "info" | "warn" | "orange" | "bad" | "pause";

/** Default icon per tone, so colour is never the only signal. */
export const TONE_GLYPH: Record<Tone, GlyphName> = {
  neutral: "pause",
  ok: "link",
  info: "refresh",
  warn: "refresh",
  orange: "linkOff",
  bad: "alert",
  pause: "pauseZ",
};
