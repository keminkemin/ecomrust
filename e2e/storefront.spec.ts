import { expect, test } from "@playwright/test";

test("homepage renders Indonesian storefront content", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Kebutuhanmu, pilihan terbaik kami." })).toBeVisible();
  await expect(page.getByRole("navigation", { name: "Navigasi utama" })).toBeAttached();
  await expect(page.getByRole("contentinfo")).toContainText("Toko Rust");
});

test("catalog route and product cards are navigable", async ({ page }) => {
  await page.goto("/produk");
  await expect(page.getByRole("heading", { name: "Semua Produk" })).toBeVisible();
  await expect(page.locator("article").first()).toBeVisible({ timeout: 10_000 });
});

test("mobile navigation exposes accessible menu control", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  const menu = page.getByRole("button", { name: "Buka menu navigasi" });
  await expect(menu).toBeVisible();
  await menu.click();
  await expect(page.getByRole("navigation", { name: "Navigasi mobile" })).toBeVisible();
});
