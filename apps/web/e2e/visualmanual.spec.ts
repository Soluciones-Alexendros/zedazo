import { expect, test } from "@playwright/test";
import visualManual from "../src/app/ejecuciones/visualmanual.json";
import { analyzeAxe, gotoSettled, SYNTHETIC_RUNNING_JOB } from "./helpers";

for (const theme of ["light", "dark"] as const) {
  test(`Ejecuciones confirma y anuncia una eliminación con teclado en ${theme}`, async ({ page }) => {
    const job = { ...SYNTHETIC_RUNNING_JOB.job, status: "completed" };
    let exists = true;
    let attempts = 0;
    await page.emulateMedia({ colorScheme: theme });
    await page.route("**/api/v1/**", async (route) => {
      const { pathname } = new URL(route.request().url());
      if (pathname === "/api/v1/health") {
        await route.fulfill({ json: { status: "ok", api_version: "0.5.1", storage_mode: "local" } });
      } else if (pathname === "/api/v1/jobs") {
        await route.fulfill({ json: { items: exists ? [job] : [] } });
      } else if (pathname === "/api/v1/jobs/" + job.job_id && route.request().method() === "DELETE") {
        attempts++;
        if (attempts === 1) {
          await route.fulfill({ status: 500, json: { error: "fixture-sintetico" } });
        } else {
          exists = false;
          await route.fulfill({ status: 204 });
        }
      } else {
        await route.fulfill({ status: 404 });
      }
    });
    const css = page.waitForResponse(`**/visualmanual/${visualManual.version}/components.css`);
    await gotoSettled(page, "/ejecuciones");
    const trigger = page.getByRole("button", { name: "Eliminar", exact: true });
    const dialog = page.getByRole("dialog", { name: "Eliminar ejecución" });
    const cancel = dialog.getByRole("button", { name: "Cancelar" });
    const confirm = dialog.getByRole("button", { name: "Eliminar ejecución" });

    await trigger.focus();
    await page.keyboard.press("Enter");
    await expect(dialog).toContainText(job.display_name);
    await expect(cancel).toBeFocused();
    expect((await css).status()).toBe(200);
    await expect(dialog).toHaveCSS("color-scheme", theme);
    await expect(dialog).toHaveCSS("--ds-leading-heading", "1.25");
    await expect(page.locator("html")).toHaveCSS("--ds-leading-heading", "1.2");
    await analyzeAxe(page);
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
    expect(attempts).toBe(0);

    await page.keyboard.press("Enter");
    await page.keyboard.press("Tab");
    await expect(confirm).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(dialog.getByRole("alert")).toHaveText("No se pudo eliminar la ejecución.");
    await expect(confirm).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(dialog).toBeHidden();
    await expect(page.getByRole("textbox", { name: "Buscar" })).toBeFocused();
    await expect(page.getByRole("heading", { name: "Sin ejecuciones" })).toBeVisible();
    await expect(page.getByRole("status").filter({ hasText: "Ejecución eliminada." })).toBeVisible();
    expect(attempts).toBe(2);
  });
}
