/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{js,ts,jsx,tsx}'],
  theme: {
    extend: {
      colors: {
        brand: {
          50: '#eef7f2',
          100: '#d5ece0',
          200: '#aed9c3',
          300: '#7bbe9e',
          400: '#489f78',
          500: '#27815b',
          600: '#1a6647',
          700: '#145139',
          800: '#11412f',
          900: '#0e3628',
          950: '#071f17',
        },
      },
    },
  },
  plugins: [],
};
