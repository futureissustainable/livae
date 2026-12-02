// Livae for Zen: X changes pages without loading a new one, so a path block (X's /i/grok) cannot rely on
// the network rule alone. This watches the address on X and sends a blocked path to the gate page.
(() => {
  const api = globalThis.browser ?? globalThis.chrome
  let blocks = []
  let last = ''
  const blocked = path => blocks.some(b => b.paths.some(p => path === p || path.startsWith(p.replace(/\/$/, '') + '/')))
  const check = () => {
    if (location.href === last) return
    last = location.href
    if (blocked(location.pathname)) location.replace(api.runtime.getURL('gate.html') + '?u=' + location.href)
  }
  api.runtime.sendMessage({ type: 'gate:path-blocks', host: location.hostname }).then(list => {
    blocks = list || []
    if (!blocks.length) return
    check()
    setInterval(check, 400)
    addEventListener('popstate', check)
  }).catch(() => {})
})()
