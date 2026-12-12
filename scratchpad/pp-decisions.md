# Entscheidungen parent-invites-parent (Owner-Review)

## E1 Ablehnung gegenueber dem beitretenden Geraet

- Frage: Soll das beitretende Geraet eine ausdrueckliche Ablehnung ("nicht angenommen") sehen?
- Wahl: Nein; es sieht nur eine Stoerung/Zeitablauf.
- Alternativen: (a) neue authentisierte Nachricht (Pro: klare UX; Contra: neue MAC/Krypto, laut
  Vorgabe unerwuenscht). (b) Status quo (Pro: keine neue Krypto; Contra: schwaecherer Hinweis).
- Umkehrbar: ja, spaeter als eigene Aenderung.

## E2 Pruefcode als reine Menschenpruefung

- Frage: Woher kommt der 4-stellige Code?
- Wahl: Zufall aus dem Core-CSPRNG, nicht aus Schluesseln abgeleitet.
- Alternativen: aus PSK per HKDF abgeleitet (Pro: bindet an Kopplung; Contra: neuer Info-String,
  Schluesselmaterial nahe an der Anzeige).
- Umkehrbar: ja (Wire-Feld `check` ist optional).

## E3 Budget

- Frage: Zaehlt eine Einladung zum Nachtbudget der Verwaltungsaenderungen?
- Wahl: Ja, 1 pro Anfrage (auch bei Abbruch), gemeinsames Budget von 3.
- Alternativen: eigenes Budget (Pro: mehr Spielraum; Contra: mehr Zustand/Angriffsflaeche).
- Umkehrbar: ja.
