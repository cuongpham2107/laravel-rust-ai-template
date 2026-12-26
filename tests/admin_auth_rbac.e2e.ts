import { execFileSync } from 'node:child_process';
import { test } from '@e2e-dev/web';
import { expect } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

test.describe('admin auth and rbac', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('admin signs in with lowercase employee code, creates role with ViewAny:Order, assigns to staff, and verifies menu visibility', async ({
        app,
        browser,
        screen,
    }) => {
        const suffix = Date.now();
        const roleName = `Xem đơn ${suffix}`;
        const staffEmail = `staffb_${suffix}@tms.local`;
        const staffCode = `NV${String(suffix).slice(-6)}`;

        await app.open('/admin/login');
        await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
        await screen.getByLabel('Mật khẩu').fill('Admin@123456');
        await screen.getByRole('button', 'Đăng nhập').tap();
        await browser.waitForURL('**/admin');

        await app.open('/admin/roles/create');
        await screen.getByLabel('Tên', { exact: true }).fill(roleName);
        await screen.getByRole('group', { name: 'orders' }).getByRole('checkbox', { name: 'Xem danh sách' }).check();
        await screen.getByRole('button', 'Tạo').tap();
        await browser.waitForURL(/\/admin\/roles\/\d+\/edit/);

        await app.open('/admin/nhan-vien/create');
        await screen.getByLabel('Họ tên').fill('Nhân viên B');
        await screen.getByLabel('Email').fill(staffEmail);
        await screen.getByLabel('Mã nhân viên').fill(staffCode);
        await screen.getByLabel('Số điện thoại').fill(`09${String(suffix).slice(-8)}`);
        await screen.getByLabel('Mật khẩu').fill('StaffB@123456');
        await screen.getByRole('checkbox', roleName).check();
        await screen.getByRole('button', 'Tạo').tap();
        await screen.getByText('Đã tạo tài khoản nhân viên').waitFor();

        await browser.clearCookies();
        await app.open('/admin/login');
        await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill(staffCode.toLowerCase());
        await screen.getByLabel('Mật khẩu').fill('StaffB@123456');
        await screen.getByRole('button', 'Đăng nhập').tap();
        await browser.waitForURL('**/admin');

        await expect(screen.getByText('Vận hành')).toBeVisible();
        await expect(screen.getByRole('link', 'Đơn hàng')).toBeVisible();
        await expect(screen.getByText('Cấu hình')).not.toBeVisible();
    });
});
