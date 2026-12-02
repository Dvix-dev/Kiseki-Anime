/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        oled: {
          black: "rgb(var(--oled-black) / <alpha-value>)",
          surface: "rgb(var(--oled-surface) / <alpha-value>)",
          raised: "rgb(var(--oled-raised) / <alpha-value>)",
          border: "rgb(var(--oled-border) / <alpha-value>)",
        },
        kiseki: {
          300: "rgb(var(--accent) / <alpha-value>)",
          400: "rgb(var(--accent) / <alpha-value>)",
          500: "rgb(var(--accent) / <alpha-value>)",
          600: "rgb(var(--accent-strong) / <alpha-value>)",
          700: "rgb(var(--accent-strong) / <alpha-value>)",
        },
      },
      fontFamily: {
        sans: ["Inter", "Segoe UI", "system-ui", "sans-serif"],
      },
    },
  },
  plugins: [],
};
