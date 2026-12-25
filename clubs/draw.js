// Draws the clubs in clubs.json as SVG text: logos, helmets and players in kit.
// Runs in a browser (window.Clubs) and in node (require).
(function (root) {
  const INK = '#2b2140';
  let uid = 0;
  const path = (l, col, extra = '') => l.stroke
    ? `<path d="${l.d}" fill="none" stroke="${col}" stroke-width="${l.stroke}" stroke-linecap="round" stroke-linejoin="round" ${extra}/>`
    : `<path d="${l.d}" fill="${col}" ${extra}/>`;
  const both = (s, w) => s + `<g transform="translate(${w} 0) scale(-1 1)">${s}</g>`;

  // The logo in a 200 x 200 box: a light edge, a dark edge, then its layers.
  function logo(club, bare) {
    const c = club.colors;
    const all = pick => club.logo.layers.map(l => l.mirror ? both(pick(l), 200) : pick(l)).join('');
    const edge = (col, w) => all(l => `<path d="${l.d}" fill="${l.stroke ? 'none' : col}" stroke="${col}" stroke-width="${w + (l.stroke || 0)}" stroke-linejoin="round" stroke-linecap="round"/>`);
    const g = (bare ? '' : edge(c.light, 20)) + edge(c.dark, 10) + all(l => path(l, c[l.fill]));
    return `<g transform="translate(100 100) scale(.88) rotate(${club.logo.turn || 0}) translate(-100 -100)">${g}</g>`;
  }
  const logoSvg = (club, bare) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200" role="img" aria-label="${club.town} ${club.name} logo">${logo(club, bare)}</svg>`;

  // A filled shape with an ink edge and one hard shadow on its right side.
  function cel(d, col, x, inside = '', w = 3) {
    const id = 'c' + (++uid);
    return `<clipPath id="${id}"><path d="${d}"/></clipPath><g clip-path="url(#${id})"><path d="${d}" fill="${col}"/>${inside}` +
      (x === null ? '' : `<path d="M${x + 6} -20H${x + 220}V520H${x - 6}Z" fill="${INK}" opacity=".17"/>`) +
      `</g><path d="${d}" fill="none" stroke="${INK}" stroke-width="${w}" stroke-linejoin="round"/>`;
  }
  const BUILD = {
    broad: { sh: 80, ch: 58, wa: 46, hip: 52, arm: 13 },
    lean: { sh: 70, ch: 49, wa: 35, hip: 50, arm: 11 },
  };

  // A player, feet at y = 470, middle at x = 0. o: back, build, skin, hair, eye, number.
  function player(club, kit, o = {}) {
    const k = typeof kit === 'string' ? club.kits[kit] : kit;
    const b = BUILD[o.build || 'broad'], { sh, ch, wa, hip, arm } = b;
    const skin = o.skin || '#e8b08c', hair = o.hair || '#6b4636', eye = o.eye || '#3f9a55';
    const sides = f => f(1) + f(-1);
    const X = (s, d) => d.replace(/(-?[\d.]+),(-?[\d.]+)/g, (_, x, y) => `${(s * x).toFixed(1)},${y}`);
    let out = `<ellipse cx="0" cy="468" rx="86" ry="11" fill="${INK}" opacity=".2"/>`;
    const tail = 'M-14,96C-70,100 -92,150 -84,214C-62,200 -40,170 -14,150Z';
    if (o.build === 'lean' && !o.back) out += cel(tail, hair, null);
    // Legs: socks, shoes, trousers.
    out += sides(s => {
      const m = s * 28;
      return cel(X(s, 'M13,376L45,376C49,398 44,424 40,444L17,444Z'), k.socks, m + 5, `<path d="M-90 394H90V408H-90Z" fill="${k.sock_band}"/>`) +
        cel(X(s, o.back ? 'M12,434L43,434C48,446 48,458 48,470L10,470C10,458 10,446 12,434Z' : 'M12,434L43,434C52,444 60,456 60,470L6,470C6,456 8,444 12,434Z'), k.shoes, m + 8, `<path d="M-90 461H90V480H-90Z" fill="${k.fittings}"/>`);
    });
    out += sides(s => cel(X(s, `M0,258L${wa},258C${hip + 4},282 ${hip + 5},304 ${hip},332L47,386L11,386L3,326L0,322Z`), k.pants, s * 28 + 6,
      `<path d="${X(s, `M${wa + 2},250C${hip + 6},282 ${hip + 7},304 ${hip + 2},332L50,390L37,390L${hip - 11},330C${hip - 7},304 ${hip - 8},282 ${wa - 10},250Z`)}" fill="${k.pants_stripe}"/>`));
    // Arms under the sleeves.
    const ax = sh + 17;
    out += sides(s => {
      const c = s * ax;
      return cel(X(s, `M${ax - arm},216L${ax + arm},216L${ax + arm - 1},292L${ax - arm + 2},292Z`), skin, c + 3) +
        cel(X(s, `M${ax - 12},284L${ax + 12},284C${ax + 24},296 ${ax + 22},326 ${ax + 8},334L${ax - 10},334C${ax - 16},328 ${ax - 17},318 ${ax - 17},314C${ax - 28},312 ${ax - 26},296 ${ax - 12},284Z`), k.gloves, c + 5,
          `<path d="M${c - 40} 280H${c + 40}V293H${c - 40}Z" fill="${k.fittings}"/>`);
    });
    // Jersey: the pattern runs over the body and both sleeves.
    const pat = club.pattern.layers.map(l => {
      const p = path(l, k[l.fill]);
      return l.mirror ? p + `<g transform="scale(-1 1)">${p}</g>` : p;
    }).join('');
    // Seen from behind, left and right change places.
    const inside = `<g transform="translate(0 146)${o.back ? ' scale(-1 1)' : ''}">${pat}</g>`;
    const cuff = `<path d="M-140 218H140V240H-140Z" fill="${k.trim}"/>`;
    out += sides(s => cel(X(s, `M${sh - 20},152C${sh + 12},150 ${sh + 34},180 ${sh + 36},230L${sh - 2},234C${sh - 4},214 ${sh - 12},204 ${sh - 20},198Z`), k.jersey, s * ax + 8, inside + cuff));
    out += cel(`M-24,142L24,142C44,144 ${sh - 8},146 ${sh + 4},168C${sh + 4},192 ${ch + 5},204 ${ch},220L${wa + 2},268L${-wa - 2},268L${-ch},220C${-ch - 5},204 ${-sh - 4},192 ${-sh - 4},168C${-sh + 8},146 -44,144 -24,142Z`, k.jersey, 26,
      inside + `<path d="M-30 136H30L16 154H-16Z" fill="${k.trim}"/>`);
    out += `<path d="M${-wa - 2} 258H${wa + 2}V270H${-wa - 2}Z" fill="${k.belt}" stroke="${INK}" stroke-width="3" stroke-linejoin="round"/>` + (o.back ? '' : `<path d="M-8 256H8V272H-8Z" fill="${k.fittings}" stroke="${INK}" stroke-width="2.5"/>`);
    out += `<text x="0" y="${o.back ? 242 : 246}" text-anchor="middle" font-family="'Saira Condensed',Impact,sans-serif" font-weight="800" font-size="${(o.back ? 66 : 58) - (o.build === 'lean' ? 6 : 0)}" fill="${k.number}" stroke="${k.number_outline}" stroke-width="7" stroke-linejoin="round" paint-order="stroke">${o.number ?? 7}</text>`;
    // Head.
    const shell = 'M-64,88C-64,34 -36,8 0,8C36,8 64,34 64,88L61,122C56,138 44,148 32,150L-32,150C-44,148 -56,138 -61,122Z';
    if (o.back) {
      out += cel(shell, k.helmet, 24, `<path d="M-9 0H9V160H-9Z" fill="${k.helmet_stripe}"/><path d="M-70 138H70V160H-70Z" fill="${k.fittings}"/>`);
      if (o.build === 'lean') out += cel('M-13,136L13,136C24,152 20,172 2,190C-18,172 -24,152 -13,136Z', hair, 5);
      return out;
    }
    out += cel(shell, k.helmet, 30, `<path d="M-9 0H9V80H-9Z" fill="${k.helmet_stripe}"/><path d="M-46 38C-38 24 -28 18 -18 15L-16 23C-26 27 -33 33 -39 43Z" fill="#fff" opacity=".6"/>`);
    out += cel('M-46,76C-24,64 24,64 46,76L47,112C44,134 22,150 0,150C-22,150 -44,134 -47,112Z', skin, 30, `<path d="M-50 60H50V82C24 72 -24 72 -50 82Z" fill="${INK}" opacity=".22"/>`);
    out += sides(s => `<path d="${X(s, 'M10,100C10,86 30,84 34,96C35,108 30,114 21,114C13,114 10,110 10,100Z')}" fill="#fff"/><ellipse cx="${s * 20}" cy="101" rx="7.5" ry="11" fill="${eye}"/><ellipse cx="${s * 20}" cy="102" rx="4" ry="6.5" fill="${INK}"/><circle cx="${s * 20 - 3}" cy="96" r="2.8" fill="#fff"/>` +
      `<path d="${X(s, o.build === 'lean' ? 'M9,95C14,85 30,83 38,94' : 'M9,94C14,86 28,85 34,92')}" fill="none" stroke="${INK}" stroke-width="3.6" stroke-linecap="round"/><path d="${X(s, 'M10,82L32,76')}" stroke="${hair}" stroke-width="5" stroke-linecap="round"/>`);
    out += `<path d="M-6 126C-2 129 4 129 8 125" fill="none" stroke="${INK}" stroke-width="3" stroke-linecap="round"/>`;
    for (const [w, c] of [[11, INK], [6, k.facemask]])
      out += `<path d="M-57 112C-46 146 46 146 57 112M-52 130C-38 160 38 160 52 130M-17 136V151M17 136V151" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
    return out;
  }
  const playerSvg = (club, kit, o) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-135 0 270 484" role="img" aria-label="${club.name} ${kit} kit, ${o && o.back ? 'back' : 'front'}">${player(club, kit, o)}</svg>`;

  // The helmet from its right side, with the logo on it.
  function helmetSvg(club, kit) {
    const k = club.kits[kit];
    const shell = 'M22,112C18,48 64,10 122,10C180,10 212,48 214,90L168,96C156,98 152,108 154,122L160,158C132,170 96,168 78,156C48,154 26,142 22,112Z';
    let bars = '';
    for (const [w, c] of [[12, INK], [7, k.facemask]])
      bars += `<path d="M158 122C184 124 206 128 224 132M160 150C184 158 204 160 218 158M224 132C228 142 224 152 218 158M192 126V157" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`;
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="8 0 232 178" role="img" aria-label="${club.name} ${kit} helmet">` +
      cel(shell, k.helmet, null, `<path d="M4,118C2,40 60,-6 122,-6C190,-6 226,40 228,94L206,94C202,52 172,24 122,24C72,24 34,58 38,118Z" fill="${k.helmet_stripe}"/><path d="M14 126C40 158 90 156 162 142V180H10Z" fill="${INK}" opacity=".17"/><path d="M62 50C72 38 86 32 98 30L99 38C86 41 76 47 69 56Z" fill="#fff" opacity=".6"/>`, 4) +
      `<g transform="translate(54 42) scale(.51)">${logo(club)}</g>` + `<circle cx="136" cy="142" r="7" fill="${k.fittings}" stroke="${INK}" stroke-width="3"/>` + bars + '</svg>';
  }

  // Colour distance (OKLab, x100), with and without red-green colour blindness.
  const lin = h => [1, 3, 5].map(i => { const v = parseInt(h.slice(i, i + 2), 16) / 255; return v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4; });
  const deutan = ([r, g, b]) => [.367 * r + .861 * g - .228 * b, .28 * r + .673 * g + .047 * b, -.012 * r + .043 * g + .969 * b].map(v => Math.min(1, Math.max(0, v)));
  const lab = ([r, g, b]) => {
    const [l, m, s] = [.4122 * r + .5363 * g + .0515 * b, .2119 * r + .6807 * g + .1074 * b, .0883 * r + .2817 * g + .63 * b].map(Math.cbrt);
    return [.2105 * l + .7936 * m - .0041 * s, 1.978 * l - 2.4286 * m + .4506 * s, .0259 * l + .7828 * m - .8087 * s];
  };
  const dist = (a, b) => Math.min(...[v => v, deutan].map(f => { const p = lab(f(lin(a))), q = lab(f(lin(b))); return 100 * Math.hypot(...p.map((v, i) => v - q[i])); }));
  const lum = h => { const [r, g, b] = lin(h); return .2126 * r + .7152 * g + .0722 * b; };
  const contrast = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + .05) / (y + .05); };
  const CLEAR = 18;
  // The visitor wears its away kit unless that is too close to the host's jersey.
  function visitorKit(host, guest) {
    const d = n => dist(host.kits.home.jersey, guest.kits[n].jersey);
    return d('away') >= CLEAR ? 'away' : d('home') > d('away') ? 'home' : 'away';
  }
  const api = { logo, logoSvg, player, playerSvg, helmetSvg, dist, contrast, visitorKit, CLEAR };
  if (typeof module !== 'undefined') module.exports = api; else root.Clubs = api;
})(typeof window === 'undefined' ? globalThis : window);
