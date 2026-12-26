import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [tailwindcss()],
    publicDir: false,
    build: {
        outDir: 'public/halogen-theme',
        emptyOutDir: true,
        rolldownOptions: {
            input: 'resources/css/halogen/theme.css',
            output: {
                assetFileNames: 'theme.css',
            },
        },
    },
});
