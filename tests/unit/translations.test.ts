import { describe, expect, it } from "vitest";
import { de } from "../../src/i18n/de";
import { en } from "../../src/i18n/en";

/** Macht aus verschachtelten Texten eine Liste aus Pfad und Text. */
function flatten(value: object, path = ""): [string, string][] {
  return Object.entries(value).flatMap(([key, child]): [string, string][] =>
    typeof child === "string" ? [[path + key, child]] : flatten(child, `${path}${key}.`),
  );
}

const english = new Map(flatten(en));
const german = new Map(flatten(de));

describe("Übersetzungen", () => {
  it("enthalten in beiden Sprachen dieselben Einträge", () => {
    expect([...german.keys()].sort()).toEqual([...english.keys()].sort());
  });
  it("enthalten keine leeren Texte", () => {
    for (const [path, text] of [...english, ...german]) expect(text.trim(), path).not.toBe("");
  });
  it("nutzen in beiden Sprachen dieselben Platzhalter", () => {
    const placeholders = (text = "") => (text.match(/\{\w+\}/g) ?? []).sort();
    for (const [path, text] of english) {
      expect(placeholders(german.get(path)), path).toEqual(placeholders(text));
    }
  });
});
