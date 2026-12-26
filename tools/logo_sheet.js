// The clubs' logos on one sheet, three by three in the clubs' order: node tools/logo_sheet.js writes scenes/tex/logos.png.
const fs = require('fs'), path = require('path'), { execSync } = require('child_process');
const HERE = path.dirname(__dirname), N = 682, clubs = JSON.parse(fs.readFileSync(path.join(HERE, 'clubs/clubs.json'))).clubs;
(async () => {
  const { createCanvas, loadImage } = require(path.join(execSync('npm root -g').toString().trim(), '@napi-rs/canvas')), cv = createCanvas(3 * N, 3 * N), c = cv.getContext('2d');
  for (const [i, { id }] of clubs.entries()) {
    const svg = fs.readFileSync(path.join(HERE, `clubs/logos/${id}.svg`), 'utf8').replace('<svg ', `<svg width="${N}" height="${N}" `);
    c.drawImage(await loadImage(Buffer.from(svg)), (i % 3) * N, Math.floor(i / 3) * N, N, N);
  }
  fs.writeFileSync(path.join(HERE, 'scenes/tex/logos.png'), cv.toBuffer('image/png'));
})();
