# Entscheidungen parent-invites-parent (Owner-Review)

## E1 Ablehnung gegenueber dem beitretenden Geraet

- Frage: Soll das beitretende Geraet eine ausdrueckliche Ablehnung ("nicht angenommen") sehen?
- Wahl (geaendert 2026-12-12, Eigner, Review I2): Ja. Die Baby-Einheit sendet `invite_declined`
  ueber den schon bestehenden authentisierten DataChannel; das Geraet loescht sein vorbereitetes
  Pairing. Kein neuer MAC, kein neuer Schluessel, keine neue Info-Zeichenfolge.
- Alternativen: (b) Status quo, nur Stoerung/Zeitablauf (Pro: nichts Neues; Contra: die Spec
  verspricht den Hinweis "nicht angenommen", und das Geraet haette ein totes Pairing behalten).
- Umkehrbar: ja.

## E2 Pruefcode als reine Menschenpruefung

- Frage: Woher kommt der 4-stellige Code?
- Wahl: Zufall aus dem Core-CSPRNG, nicht aus Schluesseln abgeleitet.
- Alternativen: aus PSK per HKDF abgeleitet (Pro: bindet an Kopplung; Contra: neuer Info-String,
  Schluesselmaterial nahe an der Anzeige).
- Umkehrbar: ja (Wire-Feld `check` ist optional).

## E3 Budget

- Frage: Zaehlt eine Einladung zum Nachtbudget der Verwaltungsaenderungen?
- Wahl (Owner 2026-12-12): Es gibt kein Nachtbudget mehr. Manager sind vertraut, und ein Limit koennte im Notfall das Hinzufuegen von Personen blockieren. Der Zaehler bleibt nur fuer die Hinweise.
- Alternativen: eigenes Budget (Pro: mehr Spielraum; Contra: mehr Zustand/Angriffsflaeche).
- Umkehrbar: ja.
