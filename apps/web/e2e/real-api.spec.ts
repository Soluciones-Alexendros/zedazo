/**
 * E2E contra API Rust real (capa 2).
 * Activar con ZEDAZO_E2E_REAL_API=1 y API en 127.0.0.1:8080.
 * Las specs con fixtures mock siguen siendo la capa 1 (componentes).
 *
 * Valida el camino navegador → export estático (proxy /api) → Rust, sin depender
 * del adaptador local-fixtures (que cachea "local" si el primer health falla).
 */
import { test, expect } from "@playwright/test";
import path from "path";
import fs from "fs";

const enabled = process.env.ZEDAZO_E2E_REAL_API === "1";
const apiBase =
  process.env.NEXT_PUBLIC_API_BASE?.trim() || "http://127.0.0.1:8080";

test.describe("API Rust real", () => {
  test.skip(!enabled, "Requiere ZEDAZO_E2E_REAL_API=1");
  test.describe.configure({ timeout: 90_000 });

  test("health de la API responde", async ({ request }) => {
    const res = await request.get(`${apiBase}/api/v1/health`);
    expect(res.ok()).toBeTruthy();
    const body = await res.json();
    expect(body.status).toBe("ok");
  });

  test("subir sample.vcf, completar la ejecución y eliminarla desde el navegador", async ({
    page,
    request,
  }) => {
    const sample = path.resolve(__dirname, "../../../examples/sample.vcf");
    expect(fs.existsSync(sample)).toBeTruthy();

    const upload = await request.post(`${apiBase}/api/v1/uploads`, {
      multipart: {
        file: {
          name: "sample.vcf",
          mimeType: "text/vcard",
          buffer: fs.readFileSync(sample),
        },
      },
    });
    expect(upload.status()).toBe(201);
    const { upload_id } = await upload.json();

    // W2-T1: commit explícito crea el job automáticamente.
    const commit = await request.post(
      `${apiBase}/api/v1/uploads/${upload_id}/commit`,
    );
    expect(commit.status()).toBe(200);
    const { job_id } = await commit.json();

    let status = "";
    for (let i = 0; i < 60; i++) {
      const get = await request.get(`${apiBase}/api/v1/jobs/${job_id}`);
      expect(get.ok()).toBeTruthy();
      const payload = await get.json();
      status = payload.job.status;
      if (status === "completed" || status === "failed") break;
      await page.waitForTimeout(500);
    }
    expect(status).toBe("completed");

    // Same-origin vía serve-out (proxy /api → 8080) o API_BASE absoluto.
    await page.goto("/", { waitUntil: "domcontentloaded" });
    const fromBrowser = await page.evaluate(async (id) => {
      const health = await fetch("/api/v1/health", { credentials: "include" });
      const job = await fetch(`/api/v1/jobs/${id}`, { credentials: "include" });
      return {
        healthOk: health.ok,
        health: health.ok ? await health.json() : null,
        jobStatus: job.status,
        job: job.ok ? await job.json() : await job.text(),
      };
    }, job_id);

    expect(fromBrowser.healthOk).toBeTruthy();
    expect(fromBrowser.health.status).toBe("ok");
    expect(fromBrowser.jobStatus).toBe(200);
    expect(fromBrowser.job.job.status).toBe("completed");
    expect(fromBrowser.job.job.job_id).toBe(job_id);

    await page.goto("/ejecuciones", { waitUntil: "domcontentloaded" });
    const row = page.getByRole("row").filter({ hasText: "sample.vcf" });
    await row.getByRole("button", { name: "Eliminar" }).click();
    const dialog = page.getByRole("dialog", { name: "Eliminar ejecución" });
    await expect(dialog.getByRole("button", { name: "Cancelar" })).toBeFocused();
    const deleted = page.waitForResponse(
      (res) => res.request().method() === "DELETE" && res.url().endsWith("/jobs/" + job_id),
    );
    await page.keyboard.press("Tab");
    await page.keyboard.press("Enter");
    expect((await deleted).status()).toBe(204);
    await expect(row).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Ejecución eliminada." })).toBeVisible();
    const remaining = await request.get(`${apiBase}/api/v1/jobs`);
    expect(remaining.status()).toBe(200);
    expect((await remaining.json()).items.map((item: { job_id: string }) => item.job_id)).not.toContain(job_id);
  });
});
