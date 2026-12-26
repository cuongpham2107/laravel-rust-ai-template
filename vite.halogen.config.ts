import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
    define: {
        'process.env.NODE_ENV': JSON.stringify('production'),
    },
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
                '@halogenhq/core',
                '@halogenhq/core/registry',
                '@inertiajs/core',
                '@tiptap/core',
                'react',
                'react/jsx-runtime',
                'react-dom',
                '@inertiajs/react',
                '@halogenhq/react',
                /^@ui-sdk\//,
            ],
        },
    },
});
