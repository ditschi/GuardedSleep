import QRCode from "qrcode";

/** Inline SVG of the QR code for `text`, rendered at build time (nothing is committed or fetched). */
export async function qrSvg(text: string, label: string): Promise<string> {
  const svg = await QRCode.toString(text, {
    type: "svg",
    errorCorrectionLevel: "M",
    margin: 3,
    color: { dark: "#14202B", light: "#FFFFFF" },
  });
  return svg.replace(
    "<svg ",
    `<svg class="qr" data-testid="fdroid-qr" role="img" aria-label="${label}" shape-rendering="crispEdges" `,
  );
}
