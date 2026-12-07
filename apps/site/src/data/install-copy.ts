// The two-device install sentence, shared by the landing page, the docs install page and the FAQ so
// that all three say the same thing (spec: two-device install wording).
export const TWO_DEVICES =
  "Install it on two devices and pair them with one QR scan: one is the baby device and stays by your baby, one is the parent device and stays with you.";

// The landing page repeats the sentence in the visitor's language (AI-translated, like the rest of
// the landing tables); the docs pages that use TWO_DEVICES are English only.
const TWO_DEVICES_TRANSLATED: Record<string, string> = {
  de: "Installiere sie auf zwei Geräten und koppele sie mit einem QR-Scan: Eines ist das Babygerät und bleibt bei deinem Baby, eines ist das Elterngerät und bleibt bei dir.",
  fr: "Installe-la sur deux appareils et associe-les avec un scan de QR code : l'un est l'appareil bébé et reste près de ton bébé, l'autre est l'appareil parent et reste avec toi.",
  es: "Instálala en dos dispositivos y empareja ambos con un escaneo de QR: uno es el dispositivo del bebé y se queda junto a tu bebé, el otro es el dispositivo de los padres y se queda contigo.",
};

export const twoDevices = (lang: string): string => TWO_DEVICES_TRANSLATED[lang] ?? TWO_DEVICES;
