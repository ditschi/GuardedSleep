/**
 * Runtime formatter for the fixed ICU subset that `crates/i18n-gen` validates: `{arg}`,
 * `{n, plural, =0 {...} one {# ...} other {...}}`, `{k, select, a {...} other {...}}`, `#` inside
 * a plural and apostrophe quoting. The generator rejects anything else at build time, so this
 * parser stays small; an unparsable template is shown as written rather than throwing in the UI.
 */

type Case = { selector: string; body: Node[] };
type Node =
  | { kind: "text"; value: string }
  | { kind: "arg"; name: string }
  | { kind: "pound" }
  | { kind: "plural"; name: string; cases: Case[] }
  | { kind: "select"; name: string; cases: Case[] };

export type MessageArgs = Readonly<Record<string, string | number>>;

class ParseError extends Error {}

/** What the parser is inside of: whether `#` is special, and whether `}` ends the message. */
interface Scope {
  inPlural: boolean;
  top: boolean;
}

/** Joins neighbouring text pieces into one text node and drops empty ones. */
function mergeText(pieces: readonly (Node | string)[]): Node[] {
  const nodes: Node[] = [];
  let text = "";
  const flush = (): void => {
    if (text) nodes.push({ kind: "text", value: text });
    text = "";
  };
  for (const piece of pieces) {
    if (typeof piece === "string") {
      text += piece;
    } else {
      flush();
      nodes.push(piece);
    }
  }
  flush();
  return nodes;
}

/** Recursive-descent parser over one template; `pos` is the only state. */
class Parser {
  private pos = 0;

  constructor(private readonly src: string) {}

  parse(): Node[] {
    return this.message({ inPlural: false, top: true });
  }

  private peek(): string {
    return this.src.charAt(this.pos);
  }

  private peekNext(): string {
    return this.src.charAt(this.pos + 1);
  }

  private atEnd(): boolean {
    return this.pos >= this.src.length;
  }

  private skipSpace(): void {
    while (!this.atEnd() && /\s/.test(this.peek())) this.pos++;
  }

  private word(): string {
    this.skipSpace();
    const match = /^[^\s,{}]+/.exec(this.src.slice(this.pos));
    if (!match) throw new ParseError(`expected a word at ${this.pos}`);
    this.pos += match[0].length;
    return match[0];
  }

  private expect(char: string): void {
    this.skipSpace();
    if (this.peek() !== char) throw new ParseError(`expected "${char}" at ${this.pos}`);
    this.pos++;
  }

  private message(scope: Scope): Node[] {
    const pieces: (Node | string)[] = [];
    while (!this.atEnd() && this.peek() !== "}") pieces.push(this.piece(scope));
    if (!this.atEnd() && scope.top) throw new ParseError(`unmatched "}" at ${this.pos}`);
    return mergeText(pieces);
  }

  private piece(scope: Scope): Node | string {
    const c = this.peek();
    if (c === "{") return this.argument(scope.inPlural);
    if (c === "#" && scope.inPlural) return this.pound();
    return c === "'" ? this.apostrophe(scope.inPlural) : this.take();
  }

  private pound(): Node {
    this.pos++;
    return { kind: "pound" };
  }

  private take(): string {
    return this.src.charAt(this.pos++);
  }

  /** Text produced by an apostrophe at the cursor: a quote, a quoted run, or a plain apostrophe. */
  private apostrophe(inPlural: boolean): string {
    const next = this.peekNext();
    if (next === "'") {
      this.pos += 2;
      return "'";
    }
    this.pos++;
    const quotes = next === "{" || next === "}" || (next === "#" && inPlural);
    return quotes ? this.quotedRun() : "'";
  }

  /** Everything up to the closing apostrophe is plain text; `''` inside is one apostrophe. */
  private quotedRun(): string {
    let text = "";
    while (!this.atEnd()) {
      if (this.peek() !== "'") {
        text += this.take();
      } else if (this.peekNext() === "'") {
        text += "'";
        this.pos += 2;
      } else {
        this.pos++;
        break;
      }
    }
    return text;
  }

  private argument(inPlural: boolean): Node {
    this.expect("{");
    const name = this.word();
    this.skipSpace();
    if (this.peek() === "}") {
      this.pos++;
      return { kind: "arg", name };
    }
    this.expect(",");
    const kind = this.word();
    if (kind !== "plural" && kind !== "select") {
      throw new ParseError(`unsupported argument type "${kind}"`);
    }
    this.expect(",");
    return {
      kind,
      name,
      cases: this.cases({ inPlural: kind === "plural" || inPlural, top: false }),
    };
  }

  private cases(scope: Scope): Case[] {
    const cases: Case[] = [];
    for (;;) {
      this.skipSpace();
      if (this.peek() === "}") {
        this.pos++;
        return cases;
      }
      if (this.atEnd()) throw new ParseError("unterminated argument");
      const selector = this.word();
      this.expect("{");
      const body = this.message(scope);
      this.expect("}");
      cases.push({ selector, body });
    }
  }
}

const parsed = new Map<string, Node[] | null>();
const pluralRules = new Map<string, Intl.PluralRules>();
const numberFormats = new Map<string, Intl.NumberFormat>();

function cached<V>(cache: Map<string, V>, key: string, make: () => V): V {
  let value = cache.get(key);
  if (value === undefined) {
    value = make();
    cache.set(key, value);
  }
  return value;
}

/** What a render pass needs besides the nodes. */
interface RenderContext {
  args: MessageArgs | undefined;
  locale: string;
  /** The number a `#` stands for, inside a plural. */
  count: number | null;
}

function pickCase(cases: readonly Case[], ...selectors: string[]): Case | undefined {
  for (const selector of selectors) {
    const found = cases.find((c) => c.selector === selector);
    if (found) return found;
  }
  return undefined;
}

function renderArg(node: Node & { kind: "arg" }, ctx: RenderContext): string {
  const value = ctx.args?.[node.name];
  return value === undefined ? `{${node.name}}` : String(value);
}

function renderPound(ctx: RenderContext): string {
  if (ctx.count === null) return "#";
  return cached(numberFormats, ctx.locale, () => new Intl.NumberFormat(ctx.locale)).format(
    ctx.count,
  );
}

function renderPlural(node: Node & { kind: "plural" }, ctx: RenderContext): string {
  const raw = ctx.args?.[node.name];
  const n = Number(raw);
  if (raw === undefined || Number.isNaN(n)) return `{${node.name}}`;
  const category = cached(pluralRules, ctx.locale, () => new Intl.PluralRules(ctx.locale)).select(
    n,
  );
  const chosen = pickCase(node.cases, `=${n}`, category, "other");
  return chosen ? render(chosen.body, { ...ctx, count: n }) : "";
}

function renderSelect(node: Node & { kind: "select" }, ctx: RenderContext): string {
  const value = String(ctx.args?.[node.name] ?? "");
  const chosen = pickCase(node.cases, value, "other");
  return chosen ? render(chosen.body, ctx) : "";
}

function renderNode(node: Node, ctx: RenderContext): string {
  switch (node.kind) {
    case "text":
      return node.value;
    case "arg":
      return renderArg(node, ctx);
    case "pound":
      return renderPound(ctx);
    case "plural":
      return renderPlural(node, ctx);
    case "select":
      return renderSelect(node, ctx);
  }
}

function render(nodes: readonly Node[], ctx: RenderContext): string {
  return nodes.map((node) => renderNode(node, ctx)).join("");
}

/** Formats one catalogue message for a locale; an unparsable template is returned unchanged. */
export function formatMessage(
  template: string,
  args: MessageArgs | undefined,
  locale: string,
): string {
  const ast = cached(parsed, template, () => {
    try {
      return new Parser(template).parse();
    } catch {
      return null;
    }
  });
  return ast === null ? template : render(ast, { args, locale, count: null });
}
