import eslint from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["dist", "coverage", "src-tauri", "design", "node_modules", "test-results"] },
  eslint.configs.recommended,
  tseslint.configs.strict,
  reactHooks.configs.flat["recommended-latest"],
);
