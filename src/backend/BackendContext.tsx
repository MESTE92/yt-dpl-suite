import { createContext, useContext } from "react";
import type { Backend } from "./types";

export const BackendContext = createContext<Backend | null>(null);

/** Liefert die Verbindung zum Rust-Teil oder ihren Ersatz in Tests. */
export function useBackend(): Backend {
  const backend = useContext(BackendContext);
  if (!backend) throw new Error("BackendContext fehlt");
  return backend;
}
