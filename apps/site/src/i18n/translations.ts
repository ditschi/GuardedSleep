// German, French and Spanish site strings (machine-translated, marked in the footer of every page).
// Excluded from `typos`, which only knows English (.typos.toml).
import type { Ui } from "./ui";

export const TRANSLATED_UI: Record<"de" | "fr" | "es", Ui> = {
  de: {
    skip: "Zum Inhalt springen",
    alphaTitle: "Frühe Alpha. Noch nicht bereit, ein Kind zu überwachen.",
    alphaText: "Bitte verlasse dich noch nicht darauf.",
    alphaLink: "Genau sehen, was es gibt",
    home: "GuardedSleep, Startseite",
    navPrimary: "Hauptmenü",
    navDocs: "Doku",
    navFaq: "FAQ",
    navGet: "Holen",
    navMenu: "MENÜ",
    navLanguage: "Sprache",
    navGithub: "GuardedSleep auf GitHub",
    external: "(externer Link)",
    footerMachine: "Dieser Text ist maschinell übersetzt. Im Zweifel gilt die englische Fassung.",
    footerLegal:
      "Bitte verlasse dich nicht darauf, dass GuardedSleep ein Kind überwacht. Diese Seite setzt keine Cookies und lädt nichts von anderswo: keine Fremd-Schriften, keine Analyse, keine Tracker.",
  },
  fr: {
    skip: "Aller au contenu",
    alphaTitle: "Alpha précoce. Pas prêt à surveiller un enfant.",
    alphaText: "Ne vous y fiez pas encore.",
    alphaLink: "Voir exactement ce qui existe",
    home: "GuardedSleep, accueil",
    navPrimary: "Principal",
    navDocs: "Docs",
    navFaq: "FAQ",
    navGet: "Obtenir",
    navMenu: "MENU",
    navLanguage: "Langue",
    navGithub: "GuardedSleep sur GitHub",
    external: "(lien externe)",
    footerMachine:
      "Ce texte est traduit automatiquement. En cas de doute, la version anglaise fait foi.",
    footerLegal:
      "Ne comptez pas sur GuardedSleep pour surveiller un enfant. Cette page ne dépose aucun cookie et ne charge rien d'ailleurs : ni polices tierces, ni analyse, ni traceurs.",
  },
  es: {
    skip: "Saltar al contenido",
    alphaTitle: "Alfa temprana. Aún no sirve para vigilar a un niño.",
    alphaText: "Por favor, no confíes todavía en ella.",
    alphaLink: "Ver exactamente qué existe",
    home: "GuardedSleep, inicio",
    navPrimary: "Principal",
    navDocs: "Docs",
    navFaq: "FAQ",
    navGet: "Obtener",
    navMenu: "MENÚ",
    navLanguage: "Idioma",
    navGithub: "GuardedSleep en GitHub",
    external: "(enlace externo)",
    footerMachine:
      "Este texto está traducido automáticamente. En caso de duda, vale la versión en inglés.",
    footerLegal:
      "Por favor, no confíes en GuardedSleep para vigilar a un niño. Esta página no usa cookies y no carga nada de otros sitios: ni fuentes de terceros, ni analítica, ni rastreadores.",
  },
};

export const TRANSLATED_SECTIONS = {
  de: {
    how: "So funktioniert es",
    evening: "Der Abend",
    alarm: "Alarm",
    status: "Stand",
    compare: "Vergleich",
    privacy: "Datenschutz",
  },
  fr: {
    how: "Comment ça marche",
    evening: "La soirée",
    alarm: "Alarme",
    status: "État",
    compare: "Comparer",
    privacy: "Vie privée",
  },
  es: {
    how: "Cómo funciona",
    evening: "La tarde",
    alarm: "Alarma",
    status: "Estado",
    compare: "Comparar",
    privacy: "Privacidad",
  },
};

export const SIDEBAR_LABELS = {
  docs: { de: "Dokumentation", fr: "Documentation", es: "Documentación" },
  install: { de: "Installieren", fr: "Installer", es: "Instalar" },
  faq: { de: "Fragen und Antworten", fr: "Questions", es: "Preguntas" },
  idea: { de: "Die Idee verstehen", fr: "Comprendre l'idée", es: "Entender la idea" },
};
