import { createContext, useContext } from "react";
import type { Language } from "../backend/types";
import { de } from "./de";
import { en, type Translation } from "./en";

export const TRANSLATIONS: Record<Language, Translation> = { de, en };

export const TranslationContext = createContext<Translation>(en);

/** Liefert alle Texte in der gewählten Sprache. */
export function useTranslation(): Translation {
  return useContext(TranslationContext);
}
