/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        oled: {
          black: "#000000",
          surface: "#0a0a0c",
          raised: "#121216",
          border: "#23232b",
        },
        kiseki: {
          50: "#f2f0ff",
          100: "#e6e1ff",
          300: "#b8a6ff",
          400: "#9b82ff",
          500: "#7c5cff",
          600: "#6a45e6",
          700: "#5433b8",
        },
      },
      fontFamily: {
        sans: ["Inter", "Segoe UI", "system-ui", "sans-serif"],
      },
    },
  },
  plugins: [],
};
