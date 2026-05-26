import type { Config } from "tailwindcss";

export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        entity:  "#8B5CF6",
        usecase: "#3B82F6",
        route:   "#10B981",
        storage: "#F59E0B",
      },
    },
  },
  plugins: [],
} satisfies Config;
