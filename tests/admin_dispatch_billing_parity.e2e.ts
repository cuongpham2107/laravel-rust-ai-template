import { execFileSync } from 'node:child_process';
import { test } from '@e2e-dev/web';
import type { WebApp, WebFixtures } from '@e2e-dev/web';
import { expect } from 'e2e';
import type { Screen } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

type App = WebApp;
type Browser = WebFixtures['browser'];

async function login(app: App, browser: Browser, screen: Screen) {
    await app.open('/admin/login');
    await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
    await screen.getByLabel('Mật khẩu').fill('Admin@123456');
    await screen.getByRole('button', { name: 'Đăng nhập' }).tap();
    await browser.waitForURL('**/admin');
}

test.describe('admin dispatch and billing parity', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', 'dispatch_billing_e2e', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('opens GPS and BDSC plan modals on the dispatch board', async ({ app, browser, screen }) => {
        await login(app, browser, screen);
        await app.open('/admin/vehicle-dispatch-board');

        await expect(screen.getByRole('heading', { name: 'Danh sách xe' })).toBeVisible();
        const vehicleRow = screen.getByRole('row', { name: /29C-88888/ }).first();
        await vehicleRow.getByRole('button', { name: 'GPS' }).tap();
        const gpsDialog = screen.getByRole('dialog');
        await expect(gpsDialog.getByText('Vị trí GPS xe 29C-88888')).toBeVisible();
        await expect(gpsDialog.getByText(/Tọa độ:/)).toBeVisible();
        await gpsDialog.getByRole('button', { name: 'Đóng' }).first().tap();

        await screen.getByRole('button', { name: 'Tạo chuyến BDSC' }).tap();
        const bdscDialog = screen.getByRole('dialog');
        await expect(bdscDialog.getByText('Tạo chuyến BDSC')).toBeVisible();
        await bdscDialog.getByLabel('Xe', { exact: true }).selectOption({ label: '29C-88888' });
        await bdscDialog.getByRole('button', { name: 'Lưu kế hoạch BDSC' }).tap();
        await screen.getByText('Đã tạo chuyến BDSC.').waitFor();
    });

    test('opens quick freight rate modal and recalculates on trip statistics', async ({ app, browser, screen }) => {
        await login(app, browser, screen);
        await app.open('/admin/trip-statistics');

        const tripRow = screen.getByRole('row', { name: /ASG-E2E-03/ }).first();
        await tripRow.waitFor();
        await tripRow.getByRole('button', { name: 'Thêm bảng giá' }).tap();
        const rateDialog = screen.getByRole('dialog');
        await expect(rateDialog.getByText('Thêm nhanh bảng giá cước')).toBeVisible();
        await rateDialog.getByLabel('Đơn giá', { exact: true }).fill('1500000');
        await rateDialog.getByRole('button', { name: 'Lưu đơn giá' }).tap();
        await screen.getByText('Đã lưu bảng giá và tính lại cước.').waitFor();
        await expect(tripRow).toContainText('1.500.000 đ');
    });
});
