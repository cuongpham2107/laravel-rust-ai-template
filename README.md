<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Bắt đầu

Cần có [Rust](https://rustup.rs), Node 24.11 trở lên và PostgreSQL 16. Có Docker thì lệnh `docker compose up` bên dưới bật sẵn PostgreSQL; đã cài PostgreSQL riêng thì bỏ qua lệnh đó và sửa `DATABASE_URL` trong `.env`. Tài khoản database cần quyền tạo database, vì mỗi test chạy trên một bản sao riêng.

```bash
docker compose up -d --wait
npm install
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
npm run dev
```

Mở http://localhost:8000. Nếu `.env` có từ trước khi project chuyển sang PostgreSQL, sửa hai dòng `DB_CONNECTION` và `DATABASE_URL` cho giống `.env.example`.

Để dùng quy trình đặc tả và test trình duyệt, cài thêm:

```bash
npm install -g @fission-ai/openspec
npx e2e-web install chromium
```

Nên có thêm [CodeGraph](https://www.npmjs.com/package/@colbymchenry/codegraph) để AI tìm code nhanh và biết sửa chỗ nào ảnh hưởng chỗ nào:

```bash
npm install -g @colbymchenry/codegraph
codegraph init
```

## Làm chức năng mới với AI

1. `/openspec-propose <chức năng>`: AI viết đặc tả, bạn đọc phần ví dụ rồi duyệt.
2. `/openspec-apply-change`: AI viết test và code.
3. `/openspec-verify-change`: đối chiếu code với đặc tả.
4. `/openspec-archive-change`: gộp vào `openspec/specs/`.

Kiểm tra trước khi commit:

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run types:check && npm run check && npm run test:e2e
```

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Contributing

We welcome bug reports and feature ideas as [issues](https://github.com/laravel/rust/issues). This repository doesn't accept pull requests from outside contributors. Instead, once the Laravel team approves an issue, an agent makes the change and opens the pull request. To learn what makes a good issue and what happens after you open one, check out the [contribution guide](CONTRIBUTING.md).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
