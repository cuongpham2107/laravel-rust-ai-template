import { web } from '@e2e-dev/web';
import type { E2EConfig } from 'e2e';

export default {
    workers: 1,
    targets: [
        {
            engine: web(),
            app: {
                url: 'http://127.0.0.1:0',
                command: {
                    executable: 'sh',
                    // Start every run from an empty database, separate from the development one.
                    args: [
                        '-c',
                        'rm -f public/hot && npm run build && cargo run -- migrate:fresh --force && exec cargo run',
                    ],
                    env: {
                        SERVER_PORT: '{port}',
                        APP_URL: 'http://127.0.0.1:{port}',
                        DB_CONNECTION: 'postgres',
                        DATABASE_URL: 'postgres://postgres:postgres@127.0.0.1/laravel_e2e',
                    },
                    inheritEnv: ['CARGO_*', 'RUSTUP_*'],
                    startupTimeout: 300_000,
                    log: '.e2e/logs/app.log',
                },
            },
        },
    ],
} satisfies E2EConfig;
