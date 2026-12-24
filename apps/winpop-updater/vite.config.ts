import { defineConfig, type Plugin } from "vite-plus";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { fileURLToPath } from "node:url";

function reactDevToolsPlugin(): Plugin {
  return {
    name: "winpop-react-devtools",
    apply: "serve",
    transformIndexHtml(html) {
      if (process.env["VITE_REACT_DEVTOOLS"] !== "1") return html;
      return html.replace(
        "</head>",
        '    <script src="http://localhost:8097"></script>\n  </head>',
      );
    },
  };
}

export default defineConfig(() => ({
  plugins: [react(), tailwindcss(), reactDevToolsPlugin()],
  resolve: {
    alias: {
      "@": fileURLToPath(new URL("./src", import.meta.url)),
    },
  },
  fmt: {
    ignorePatterns: ["dist/**", "src-tauri/**"],
  },
  lint: {
    ignorePatterns: ["dist/**", "src-tauri/**"],
  },
  clearScreen: false,
  server: {
    port: 1423,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
