import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { test } from '@e2e-dev/web';
import { expect } from 'e2e';

const E2E_DATABASE_URL = 'postgres://postgres:postgres@127.0.0.1/laravel_e2e';

test.describe('admin billing and settlement', () => {
    test.beforeAll(() => {
        execFileSync('./target/debug/laravel-rust-demo', ['db:seed', 'billing_e2e', '--force'], {
            env: {
                ...process.env,
                DATABASE_URL: E2E_DATABASE_URL,
            },
            stdio: 'inherit',
        });
    });

    test('accountant selects waiting mode, adds manual fee, settles trip, and confirms edit controls lock', async ({
        app,
        browser,
        screen,
    }) => {
        await app.open('/admin/login');
        await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
        await screen.getByLabel('Mật khẩu').fill('Admin@123456');
        await screen.getByRole('button', 'Đăng nhập').tap();
        await browser.waitForURL('**/admin');

        await app.open('/admin/trip-statistics');
        const tripRow = screen.getByRole('row', /ASG-E2E-01/);
        await tripRow.waitFor();

        await tripRow.getByRole('button', 'Chi tiết').tap();
        await screen.getByText('Chi tiết cước chuyến ASG-E2E-01').waitFor();

        await screen.getByLabel('Kiểu chờ Điểm lấy #1: Kho Nội Bài').selectOption({ value: 'engine_off' });
        await screen.getByLabel('Kiểu chờ Điểm trả #1: Kho Thái Nguyên').selectOption({ value: 'engine_off' });
        await screen.getByText('Phí chờ: 50.000 đ').waitFor();

        await screen.getByRole('tab', /Phí khác/).tap();
        await screen.getByLabel('Thành tiền phí tay').fill('90000');
        await screen.getByLabel('Ghi chú phí').fill('Vé cầu đường E2E');
        await screen.getByRole('button', 'Thêm phí tay').tap();
        await screen.getByText('Phí khác: 90.000 đ').waitFor();

        await screen.getByRole('button', 'Chốt cước chuyến này').tap();
        await screen.getByRole('dialog').getByText('Đã chốt').waitFor();

        await expect(screen.getByRole('button', 'Tính lại cước')).toBeDisabled();
        await expect(screen.getByRole('button', 'Thêm phí tay')).toBeDisabled();
        await expect(screen.getByRole('button', 'Xóa phí')).toBeDisabled();
    });

    test('accountant settles trip, attaches invoice, and downloads ASGL billing statement xlsx', async ({
        app,
        browser,
        screen,
    }) => {
        await app.open('/admin/login');
        await screen.getByLabel('Email / Số điện thoại / Mã nhân viên').fill('nv001');
        await screen.getByLabel('Mật khẩu').fill('Admin@123456');
        await screen.getByRole('button', 'Đăng nhập').tap();
        await browser.waitForURL('**/admin');

        await app.open('/admin/trip-statistics');
        const tripRow = screen.getByRole('row', /ASG-E2E-02/);
        await tripRow.waitFor();

        await tripRow.getByRole('button', 'Chốt cước').tap();
        await screen.getByText('Đã chốt cước 1 chuyến.').waitFor();
        await tripRow.getByRole('button', 'Hóa đơn').waitFor();

        await tripRow.getByRole('button', 'Hóa đơn').tap();
        await screen.getByLabel('Ký hiệu hóa đơn').fill('1C26TAA');
        await screen.getByLabel('Số hóa đơn').fill('00000123');
        await screen.getByLabel('Ngày hóa đơn').fill('2026-12-25');
        await screen.getByRole('button', 'Lưu hóa đơn').tap();
        await tripRow.getByText('1C26TAA/00000123').waitFor();

        await screen.getByLabel('Chọn chuyến ASG-E2E-02').check();
        await screen.getByLabel('Mẫu bảng kê').selectOption({ value: 'ASGL' });

        const download = await browser.waitForDownload(async () => {
            await screen.getByRole('button', 'Xuất bảng kê (.xlsx)').tap();
        });

        expect(download.suggestedFilename).toBe('bang-ke-asgl.xlsx');
        expect(fs.statSync(download.absolutePath).size).toBeGreaterThan(1000);
        await expect(tripRow.getByText('1C26TAA/00000123')).toBeVisible();
    });
});
