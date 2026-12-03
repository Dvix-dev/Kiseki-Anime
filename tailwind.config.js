/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        ink: {
          950: "rgb(var(--ink-950) / <alpha-value>)",
          900: "rgb(var(--ink-900) / <alpha-value>)",
          850: "rgb(var(--ink-850) / <alpha-value>)",
          800: "rgb(var(--ink-800) / <alpha-value>)",
        },
        line: "rgb(var(--line) / <alpha-value>)",
        paper: "rgb(var(--paper) / <alpha-value>)",
        accent: "rgb(var(--accent) / <alpha-value>)",
        white: "rgb(var(--paper) / <alpha-value>)",
        /* Alias heredados para no romper las clases existentes. */
        oled: {
          black: "rgb(var(--ink-950) / <alpha-value>)",
          surface: "rgb(var(--ink-900) / <alpha-value>)",
          raised: "rgb(var(--ink-850) / <alpha-value>)",
          border: "rgb(var(--line) / <alpha-value>)",
        },
        kiseki: {
          300: "rgb(var(--accent) / <alpha-value>)",
          400: "rgb(var(--accent) / <alpha-value>)",
          500: "rgb(var(--accent) / <alpha-value>)",
          600: "rgb(var(--accent-strong) / <alpha-value>)",
          700: "rgb(var(--accent-strong) / <alpha-value>)",
        },
        /* Grises del sistema. */
        slate: {
          200: "rgb(229 229 234 / <alpha-value>)",
          300: "rgb(209 209 214 / <alpha-value>)",
          400: "rgb(174 174 178 / <alpha-value>)",
          500: "rgb(142 142 147 / <alpha-value>)",
          600: "rgb(124 124 128 / <alpha-value>)",
          700: "rgb(99 99 102 / <alpha-value>)",
          800: "rgb(72 72 74 / <alpha-value>)",
          900: "rgb(44 44 46 / <alpha-value>)",
        },
        rose: {
          300: "rgb(255 138 132 / <alpha-value>)",
          400: "rgb(255 105 97 / <alpha-value>)",
          500: "rgb(255 69 58 / <alpha-value>)",
        },
        amber: {
          400: "rgb(255 179 64 / <alpha-value>)",
        },
        emerald: {
          400: "rgb(48 209 88 / <alpha-value>)",
        },
      },
      fontFamily: {
        sans: [
          "-apple-system",
          "BlinkMacSystemFont",
          "SF Pro Text",
          "SF Pro Display",
          "Segoe UI Variable Text",
          "Segoe UI",
          "system-ui",
          "Helvetica Neue",
          "Arial",
          "sans-serif",
        ],
        display: [
          "-apple-system",
          "BlinkMacSystemFont",
          "SF Pro Display",
          "Segoe UI Variable Display",
          "Segoe UI",
          "system-ui",
          "sans-serif",
        ],
      },
      borderRadius: {
        none: "0",
        sm: "4px",
        DEFAULT: "6px",
        md: "8px",
        lg: "10px",
        xl: "12px",
        "2xl": "16px",
        "3xl": "22px",
        full: "9999px",
      },
      boxShadow: {
        sm: "0 1px 2px rgb(0 0 0 / 0.28)",
        DEFAULT: "0 2px 8px rgb(0 0 0 / 0.28)",
        md: "0 6px 20px rgb(0 0 0 / 0.32)",
        lg: "0 12px 34px rgb(0 0 0 / 0.36)",
        xl: "0 20px 50px rgb(0 0 0 / 0.42)",
        "2xl": "0 32px 80px rgb(0 0 0 / 0.5)",
        none: "none",
      },
      transitionTimingFunction: {
        smooth: "cubic-bezier(0.32, 0.72, 0, 1)",
      },
    },
  },
  plugins: [],
};
