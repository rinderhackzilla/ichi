// Shared bits for the "Stille Bühne" concept pages (illustrative data only).
const G = window.GAMES, A = (g, k) => '../assets/' + g[k];
const ic = {
  search: '<svg class="i" viewBox="0 0 24 24"><circle cx="11" cy="11" r="6.5"/><path d="m20 20-4.2-4.2"/></svg>',
  tv: '<svg class="i" viewBox="0 0 24 24"><rect x="3" y="5" width="18" height="12" rx="2.5"/><path d="M9 21h6"/></svg>',
  gear: '<svg class="i" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M5.5 18.5l1.7-1.7M16.8 7.2l1.7-1.7"/></svg>',
  play: '<svg class="i f" viewBox="0 0 24 24"><path d="M8 5.5v13l10.5-6.5z"/></svg>',
  dl: '<svg class="i" viewBox="0 0 24 24"><path d="M12 4v11M7 10l5 5 5-5M5 20h14"/></svg>',
  star: '<svg class="i" viewBox="0 0 24 24"><path d="m12 3.5 2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8L3.5 9.7l5.9-.9z"/></svg>',
  more: '<svg class="i f" viewBox="0 0 24 24"><circle cx="6" cy="12" r="1.7"/><circle cx="12" cy="12" r="1.7"/><circle cx="18" cy="12" r="1.7"/></svg>',
  back: '<svg class="i" viewBox="0 0 24 24"><path d="M15 5 8 12l7 7"/></svg>',
  next: '<svg class="i" viewBox="0 0 24 24"><path d="m9 5 7 7-7 7"/></svg>',
  close: '<svg class="i" viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18"/></svg>',
  expand: '<svg class="i" viewBox="0 0 24 24"><path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/></svg>',
  ext: '<svg class="i" viewBox="0 0 24 24"><path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/></svg>',
  heart: '<svg class="i" viewBox="0 0 24 24"><path d="M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.6-7 10-7 10z"/></svg>',
  bell: '<svg class="i" viewBox="0 0 24 24"><path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 20h4"/></svg>',
};
function header(active) {
  const tabs = ['Home', 'Meine Spiele', 'Entdecken', 'Mein Gaming'].map(t => `<span class="${t === active ? 'on' : ''}">${t}</span>`).join('');
  return `<header class="top"><div class="mark"><i></i>ICHI</div><nav>${tabs}</nav>
  <div class="tools"><div class="search veil">${ic.search}Spiele, Store, Befehle<kbd>Strg K</kbd></div><span class="ib">${ic.tv}</span><span class="ib">${ic.gear}</span></div></header>`;
}
const topCss = `
header.top { position: absolute; z-index: 10; top: 0; left: 0; right: 0; height: 76px; padding: 0 var(--m); display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; }
header.top::before { content: ''; position: absolute; inset: 0 0 -30px; z-index: -1; background: linear-gradient(180deg, rgb(0 0 0 / .35), transparent); }
header.top nav { display: flex; gap: 34px; }
header.top nav span { position: relative; font: 500 14.5px/1 var(--sans); color: var(--text-2); padding: 8px 0; }
header.top nav span.on { color: var(--text); }
header.top nav span.on::after { content: ''; position: absolute; left: 0; right: 0; bottom: -2px; height: 1.5px; background: var(--text); }
header.top .tools { justify-self: end; display: flex; align-items: center; gap: 6px; }
header.top .search { display: flex; align-items: center; gap: 10px; width: 250px; height: 38px; padding: 0 14px; border-radius: 999px; color: var(--text-3); font-size: 13.5px; }
header.top .search kbd { margin-left: auto; font: 500 11px/1 var(--sans); }
header.top .ib { width: 38px; height: 38px; display: grid; place-items: center; color: var(--text-2); }`;
document.head.insertAdjacentHTML('beforeend', `<style>${topCss}</style>`);
