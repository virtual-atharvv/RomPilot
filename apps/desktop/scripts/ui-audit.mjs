#!/usr/bin/env node
/* global console, document, fetch, setTimeout, window */
/**
 * Dev-only visual, layout, CSS-token, and axe-core WCAG accessibility audit for RomPilot desktop UI.
 * Builds/serves `dist/` over localhost, captures screenshots across locales/themes/states,
 * and exits non-zero if any axe-core violation, external font request, or horizontal overflow occurs.
 */
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';
import AxeBuilder from '@axe-core/playwright';
import { chromium } from 'playwright';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const DESKTOP_ROOT = path.resolve(__dirname, '..');
const DIST_DIR = path.join(DESKTOP_ROOT, 'dist');

function parseArgs(argv) {
  let outDir = path.join(DESKTOP_ROOT, 'ui-audit-screenshots');
  let port = 4173;
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--out-dir' && argv[i + 1]) {
      outDir = path.resolve(argv[i + 1]);
      i += 1;
    } else if (argv[i] === '--port' && argv[i + 1]) {
      port = Number(argv[i + 1]) || 4173;
      i += 1;
    }
  }
  return { outDir, port };
}

function resolveChromiumExecutable() {
  const cacheRoot = path.join(os.homedir(), '.cache', 'ms-playwright');
  if (fs.existsSync(cacheRoot)) {
    const entries = fs
      .readdirSync(cacheRoot)
      .filter((name) => name.startsWith('chromium_headless_shell-') || name.startsWith('chromium-'))
      .sort()
      .reverse();
    for (const dir of entries) {
      const candidates = [
        path.join(cacheRoot, dir, 'chrome-headless-shell-linux64', 'chrome-headless-shell'),
        path.join(cacheRoot, dir, 'chrome-linux64', 'chrome'),
      ];
      for (const candidate of candidates) {
        if (fs.existsSync(candidate)) {
          return candidate;
        }
      }
    }
  }
  return undefined;
}

async function waitForServer(url, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(url);
      if (res.ok) {
        return;
      }
    } catch {
      // Retry until ready.
    }
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  throw new Error(`Timed out waiting for preview server at ${url}`);
}

async function runAudit() {
  const { outDir, port } = parseArgs(process.argv.slice(2));
  if (!fs.existsSync(DIST_DIR)) {
    throw new Error(`Missing ${DIST_DIR}. Run \`npm run build\` before ui-audit.`);
  }
  fs.mkdirSync(outDir, { recursive: true });

  const viteBin = path.join(DESKTOP_ROOT, 'node_modules', '.bin', 'vite');
  const serverUrl = `http://127.0.0.1:${port}`;
  const server = spawn(viteBin, ['preview', '--host', '127.0.0.1', '--port', String(port), '--strictPort'], {
    cwd: DESKTOP_ROOT,
    stdio: ['ignore', 'pipe', 'pipe'],
  });

  const externalRequests = [];
  const consoleErrors = [];
  const failures = [];
  const report = {
    screenshots: [],
    axeChecks: [],
    tokenAudit: null,
    overflowChecks: [],
    hitTargetWarnings: [],
  };

  let browser;
  try {
    await waitForServer(serverUrl);
    const executablePath = resolveChromiumExecutable();
    browser = await chromium.launch({
      ...(executablePath ? { executablePath } : {}),
      headless: true,
      args: ['--no-sandbox'],
    });

    const context = await browser.newContext({
      viewport: { width: 1040, height: 760 },
      colorScheme: 'dark',
    });
    const page = await context.newPage();

    page.on('request', (req) => {
      const reqUrl = req.url();
      if (!reqUrl.startsWith(serverUrl) && !reqUrl.startsWith('data:') && !reqUrl.startsWith('blob:')) {
        externalRequests.push(reqUrl);
      }
    });
    page.on('pageerror', (err) => consoleErrors.push(err.message));

    async function assertAxeClean(label) {
      const result = await new AxeBuilder({ page }).analyze();
      report.axeChecks.push({ label, violations: result.violations.length });
      if (result.violations.length > 0) {
        const summary = result.violations
          .map((v) => {
            const sample = v.nodes.slice(0, 3).map((n) => n.target.join(' ')).join(', ');
            return `${v.id} (${v.impact}): ${v.nodes.length} node(s) [${sample}]`;
          })
          .join('; ');
        failures.push(`axe-core [${label}]: ${summary}`);
      }
    }

    async function assertNoOverflow(label, rootFontPct = 100) {
      await page.evaluate((pct) => {
        document.documentElement.style.fontSize = pct === 100 ? '' : `${pct}%`;
      }, rootFontPct);
      const dims = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
        scrollHeight: document.documentElement.scrollHeight,
      }));
      report.overflowChecks.push({ label, rootFontPct, ...dims });
      if (dims.scrollWidth > dims.innerWidth + 1) {
        failures.push(
          `Horizontal overflow [${label} @ ${rootFontPct}%]: scrollWidth=${dims.scrollWidth} > innerWidth=${dims.innerWidth}`,
        );
      }
      await page.evaluate(() => {
        document.documentElement.style.fontSize = '';
      });
    }

    async function snap(filename) {
      const filePath = path.join(outDir, filename);
      await page.screenshot({ path: filePath, fullPage: false });
      report.screenshots.push(filePath);
    }

    await page.goto(serverUrl, { waitUntil: 'networkidle' });
    await page.evaluate(() => document.fonts.ready);

    // 1. Token & font verification on built styles.
    report.tokenAudit = await page.evaluate(() => {
      const sizes = new Set();
      const radii = new Set();
      const hitTargetIssues = [];
      for (const el of document.querySelectorAll('body *')) {
        const style = window.getComputedStyle(el);
        if (style.display === 'none' || style.visibility === 'hidden') continue;
        sizes.add(style.fontSize);
        if (style.borderRadius && style.borderRadius !== '0px') {
          radii.add(style.borderRadius);
        }
        const tag = el.tagName.toLowerCase();
        const role = el.getAttribute('role');
        if (
          (tag === 'button' || role === 'tab') &&
          !el.closest('[hidden]') &&
          el.getBoundingClientRect().width > 0
        ) {
          const rect = el.getBoundingClientRect();
          if (rect.height > 0 && rect.height < 35.5 && !el.classList.contains('locale-button')) {
            hitTargetIssues.push({
              text: el.textContent?.trim(),
              className: el.className,
              height: rect.height,
            });
          }
        }
      }
      const rootStyles = window.getComputedStyle(document.documentElement);
      const headerBrand = document.querySelector('.brand-wordmark');
      return {
        fontFamiliesLoaded: Array.from(document.fonts)
          .filter((f) => f.status === 'loaded')
          .map((f) => `${f.family}:${f.weight}`),
        distinctComputedFontSizes: Array.from(sizes).sort(),
        distinctBorderRadii: Array.from(radii).sort(),
        brandFont: headerBrand ? window.getComputedStyle(headerBrand).fontFamily : null,
        rootFont: rootStyles.fontFamily,
        hitTargetIssues,
      };
    });

    if (report.tokenAudit.hitTargetIssues.length > 0) {
      report.hitTargetWarnings.push(...report.tokenAudit.hitTargetIssues);
    }
    const fontSizeValues = report.tokenAudit.distinctComputedFontSizes.map((s) => Number.parseFloat(s));
    if (fontSizeValues.length > 6) {
      failures.push(
        `Too many distinct font sizes (${fontSizeValues.length} > 6): ${report.tokenAudit.distinctComputedFontSizes.join(', ')}`,
      );
    }
    if (Math.min(...fontSizeValues) < 13) {
      failures.push(
        `Computed font size below 13px detected: ${report.tokenAudit.distinctComputedFontSizes.join(', ')}`,
      );
    }
    if (report.tokenAudit.distinctBorderRadii.length > 3) {
      failures.push(
        `Too many distinct border radii (${report.tokenAudit.distinctBorderRadii.length} > 3): ${report.tokenAudit.distinctBorderRadii.join(', ')}`,
      );
    }

    // 2. Dark Ink captures @ 1040x760 across Phone + tabs + dialogs across EN/HI/ES.
    await assertAxeClean('dark-en-phone-1040x760');
    await assertNoOverflow('dark-en-phone-1040x760');
    await assertNoOverflow('dark-en-phone-1040x760-zoom125', 125);
    await snap('01-dark-en-phone-1040x760.png');

    await page.getByRole('button', { name: 'Settings' }).click();
    await assertAxeClean('dark-en-settings-popover');
    await snap('02-dark-en-settings-popover.png');

    await page.getByRole('button', { name: 'Light' }).click();
    await page.waitForTimeout(220);
    await assertAxeClean('light-en-phone-with-popover');
    await page.keyboard.press('Escape');
    await assertNoOverflow('light-en-phone-1040x760');
    await snap('03-light-en-phone-1040x760.png');

    await page.getByRole('button', { name: 'Settings' }).click();
    await page.getByRole('button', { name: 'Dark' }).click();
    await page.waitForTimeout(220);
    await page.getByRole('button', { name: 'About & technical status' }).click();
    await assertAxeClean('dark-en-about-dialog');
    await snap('04-dark-en-about-dialog.png');
    await page.keyboard.press('Escape');

    await page.getByRole('button', { name: 'Tools setup' }).click();
    await assertAxeClean('dark-en-tools-dialog');
    await snap('05-dark-en-tools-dialog.png');
    await page.keyboard.press('Escape');

    for (const [tabName, fileSlug] of [
      ['Verdict', 'verdict'],
      ['Files', 'files'],
      ['ROMs', 'roms'],
      ['Help', 'help'],
      ['Advanced', 'advanced'],
    ]) {
      await page.getByRole('tab', { name: tabName }).click();
      await assertAxeClean(`dark-en-${fileSlug}`);
      await assertNoOverflow(`dark-en-${fileSlug}`);
      await snap(`06-dark-en-${fileSlug}-1040x760.png`);
    }

    // 3. Hindi and Spanish parity + Light Parchment verification at 1040x760 & 1440x900 & 800x600.
    await page.getByRole('tab', { name: 'Phone' }).click();
    await page.getByRole('button', { name: 'हिन्दी' }).click();
    await assertAxeClean('dark-hi-phone-1040x760');
    await assertNoOverflow('dark-hi-phone-1040x760-zoom125', 125);
    await snap('07-dark-hi-phone-1040x760.png');

    await page.getByRole('button', { name: 'Español' }).click();
    await assertAxeClean('dark-es-phone-1040x760');
    await assertNoOverflow('dark-es-phone-1040x760-zoom125', 125);
    await snap('08-dark-es-phone-1040x760.png');

    await page.getByRole('button', { name: 'English' }).click();
    await page.setViewportSize({ width: 1440, height: 900 });
    await assertAxeClean('dark-en-phone-1440x900');
    await assertNoOverflow('dark-en-phone-1440x900');
    await snap('09-dark-en-phone-1440x900.png');

    for (const vp of [
      { width: 800, height: 600 },
      { width: 1920, height: 1080 },
    ]) {
      await page.setViewportSize(vp);
      await assertNoOverflow(`viewport-${vp.width}x${vp.height}`);
    }
  } finally {
    if (browser) {
      await browser.close();
    }
    server.kill('SIGTERM');
  }

  if (externalRequests.length > 0) {
    failures.push(`External requests detected: ${externalRequests.join(', ')}`);
  }
  if (consoleErrors.length > 0) {
    failures.push(`Page runtime errors: ${consoleErrors.join('; ')}`);
  }

  console.log(JSON.stringify({ ...report, failures }, null, 2));
  if (failures.length > 0) {
    process.exitCode = 1;
  }
}

runAudit().catch((err) => {
  console.error(err);
  process.exit(1);
});
