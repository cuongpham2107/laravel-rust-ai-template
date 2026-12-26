import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite-plus';

export default defineConfig({
    plugins: [react()],
    publicDir: false,
    build: {
        outDir: 'public/halogen-extensions',
        emptyOutDir: true,
        manifest: 'manifest.json',
        lib: {
            entry: 'resources/js/halogen-extensions.ts',
            formats: ['es'],
            fileName: () => 'extensions.js',
        },
        rolldownOptions: {
            external: [
                'react',
                'react/jsx-runtime',
                'react-dom',
                '@inertiajs/react',
                '@inertiajs/core',
                '@halogenhq/core',
                '@halogenhq/core/registry',
                '@halogenhq/react',
                '@tiptap/core',
            ],
        },
    },
});
