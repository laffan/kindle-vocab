const $ = selector => document.querySelector(selector)
const invoke = window.__TAURI__.core.invoke
const search = $('input')
const sort = $('select')
const notice = $('#notice')
const device = $('#device')
let words = []
let busy = false

function element(tag, text) {
  const node = document.createElement(tag)
  node.textContent = text
  return node
}

function render() {
  search.hidden = sort.hidden = !words.length
  $('#empty').hidden = !!words.length
  $('#count').textContent = words.length || ''
  const query = search.value.trim().toLowerCase()
  const matches = words.filter(item =>
    [item.word, item.book].some(value => value.toLowerCase().includes(query)))
  if (sort.selectedIndex) matches.sort((a,b) => a.word.localeCompare(b.word))
  const list = $('#list')
  list.replaceChildren()
  if (!matches.length && words.length) list.append(element('p','No matching words.'))
  for (const {word, lang, time, usage, book} of matches) {
    const row = document.createElement('article')
    if (time) row.append(element('time',new Date(time).toLocaleDateString()))
    row.append(element('strong',word),element('small',lang.toUpperCase()))
    if (usage) row.append(element('p',usage))
    if (book) row.append(element('cite',book))
    list.append(row)
  }
}

async function refresh() {
  words = await invoke('words')
  render()
}

async function sync(manual = false) {
  if (busy) return
  busy = true
  const buttons = document.querySelectorAll('button')
  try {
    let added
    if (manual) {
      buttons.forEach(button => button.disabled = true)
      added = await invoke('choose')
    } else {
      const [connected, count] = await invoke('scan')
      device.textContent = connected ? 'Kindle connected' : 'No Kindle connected'
      device.classList.toggle('connected',connected)
      added = count
    }
    if (added !== null) {
      await refresh()
      notice.textContent = added ? 'Added ' + added + (added === 1 ? ' word.' : ' words.') : 'No new words found.'
    }
  } catch (error) {
    if (!manual) device.textContent = 'Sync failed'
    notice.textContent = 'Could not import vocabulary. ' + error
  } finally {
    busy = false
    buttons.forEach(button => button.disabled = false)
  }
}

search.oninput = sort.onchange = render
$('#manual').onclick = $('#import').onclick = () => sync(true)
refresh().catch(error => notice.textContent = 'Could not read library. ' + error)
  .finally(() => {
    sync()
    setInterval(() => sync(), 3000)
  })
