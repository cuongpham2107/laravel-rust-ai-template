import { expect, test } from 'e2e';

test('the welcome page renders in a browser', async ({ app, screen }) => {
    await app.open('/');

    await expect(screen.getByRole('heading', "Let's get started")).toBeVisible();
});
