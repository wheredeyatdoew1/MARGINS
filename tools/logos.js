// Draws every logo of a folder of SVGs into PNGs: node logos.js SVGS OUT SIZE (needs playwright).
const fs = require('fs'), path = require('path');
const [from, to, size] = process.argv.slice(2);
(async () => {
  const browser = await require('playwright').chromium.launch();
  const page = await browser.newPage({ viewport: { width: +size, height: +size } });
  for (const f of fs.readdirSync(from).filter((f) => f.endsWith('.svg'))) {
    const src = 'data:image/svg+xml;base64,' + fs.readFileSync(path.join(from, f)).toString('base64');
    await page.setContent(`<style>*{margin:0}</style><img src="${src}" style="width:100vw;height:100vh;object-fit:contain">`);
    await page.locator('img').evaluate((i) => i.decode());
    await page.screenshot({ path: path.join(to, f.replace('.svg', '.png')), omitBackground: true });
  }
  await browser.close();
})();
