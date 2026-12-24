import { web } from '@e2e-dev/web';
import type { E2EConfig } from 'e2e';

const database = 'storage/app/e2e.sqlite';

export default {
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
                        `rm -f ${database}* && npm run build && cargo run -- migrate --force && exec cargo run`,
                    ],
                    env: {
                        SERVER_PORT: '{port}',
                        APP_URL: 'http://127.0.0.1:{port}',
                        DB_CONNECTION: 'sqlite',
                        DATABASE_URL: `sqlite://${database}?mode=rwc`,
                    },
                    inheritEnv: ['CARGO_*', 'RUSTUP_*'],
                    startupTimeout: 300_000,
                    log: '.e2e/logs/app.log',
                },
            },
        },
    ],
} satisfies E2EConfig;
