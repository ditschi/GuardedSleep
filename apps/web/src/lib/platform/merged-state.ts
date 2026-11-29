import { writable, type Readable } from "svelte/store";

/**
 * A screen state that two parts publish into: the model's own state and the talk-back fields. The
 * store always carries the merge of the latest of both.
 */
export class MergedState<S extends F, F> {
  private base: S;
  private fields: F;
  private readonly store;

  constructor(initialBase: S, initialFields: F) {
    this.base = initialBase;
    this.fields = initialFields;
    this.store = writable<S>(initialBase);
  }

  get readable(): Readable<S> {
    return this.store;
  }

  setBase(base: S): void {
    this.base = base;
    this.publish();
  }

  setFields(fields: F): void {
    this.fields = fields;
    this.publish();
  }

  private publish(): void {
    this.store.set({ ...this.base, ...this.fields });
  }
}
