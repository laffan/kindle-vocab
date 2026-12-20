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
  for (const {word, lang, time, usage, book, definition} of matches) {
    const row = document.createElement('article')
    if (time) row.append(element('time',new Date(time).toLocaleDateString()))
    row.append(element('strong',word),element('small',lang.toUpperCase()))
    if (definition) {
      const meaning = element("p", definition)
      meaning.className = "definition"
      row.append(meaning)
    }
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
  const buttons = document.querySelectorAll("#manual,#import")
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
      generate()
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

const pane = $('dialog')
const provider = $('#provider')
const model = $('#model')
const custom = $('#custom')
const key = $('#key')
const statusLine = $('#progress span')
const retry = $('#retry')
const presets = {
  openai: ['gpt-4.1-mini', 'gpt-4o-mini', 'gpt-4.1'],
  anthropic: ['claude-haiku-4-5', 'claude-sonnet-4-6']
}

function showModels(saved = '') {
  key.value = ''
  $('#error').textContent = ''
  $('#credentials').hidden = !provider.value
  const choices = presets[provider.value] || []
  model.replaceChildren(...choices.map(name => new Option(name, name)), new Option('Custom model…', ''))
  if (saved) model.value = choices.includes(saved) ? saved : ''
  custom.value = model.value ? '' : saved
  model.onchange()
}

model.onchange = () => {
  custom.hidden = !!model.value
  custom.required = !!provider.value && !model.value
}
provider.onchange = () => showModels()
$('#settings').onclick = async () => {
  try {
    const [active, saved] = await invoke('settings')
    provider.value = active
    showModels(saved)
    pane.showModal()
  } catch (error) {
    notice.textContent = error
  }
}
$('#cancel').onclick = () => pane.close()
pane.onclose = () => key.value = ''
$('form').onsubmit = async event => {
  event.preventDefault()
  const save = $('#save')
  save.disabled = true
  try {
    await invoke('save_settings', {
      provider: provider.value,
      model: model.value || custom.value,
      key: key.value
    })
    pane.close()
    generate()
  } catch (error) {
    $('#error').textContent = error
  } finally {
    save.disabled = false
  }
}

let generating = false
let queued = false
async function generate() {
  if (generating) {
    queued = true
    return
  }
  generating = true
  retry.hidden = true
  try {
    statusLine.textContent = ''
    if (!(await invoke('settings'))[0]) return
    while (words.some(item => !item.definition)) {
      const remaining = words.filter(item => !item.definition).length
      statusLine.textContent = 'Generating definitions · ' + remaining + ' left'
      if (!await invoke('define')) break
      await refresh()
    }
    statusLine.textContent = ''
  } catch (error) {
    statusLine.textContent = 'Definitions paused. ' + error
    retry.hidden = false
  } finally {
    generating = false
    if (queued) {
      queued = false
      generate()
    }
  }
}
retry.onclick = generate
