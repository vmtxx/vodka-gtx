import { invoke } from '@tauri-apps/api/core'
import { backendText } from '../../backend-text'
import { confirmAction } from '../../confirm'
import { icons } from '../../controls'
import { setNotice } from '../../feedback'
import { t } from '../../i18n'
import { formatBytes, isBusyProcess, tx } from '../../render'
import { state } from '../../state'
import type { StorageInfo, StoragePart } from '../../types'
import { esc } from '../../ui'
import { views } from '../../views'

/** Settings → Folders → Storage: the persistent data folder, what each part
 *  of it takes, and buttons to delete one part or everything. */
const parts: { part: Exclude<StoragePart, 'all'>; label: string; description: string }[] = [
  { part: 'shaders', label: 'Shader cache',
    description: 'Translated shaders and pipelines. The game rebuilds them, so the next start takes longer.' },
  { part: 'cache', label: 'Streaming cache',
    description: 'DirectStorage and image caches. Rebuilt while you play.' },
  { part: 'saves', label: 'Saves', description: 'Your story progress. Deleting it cannot be undone.' },
  { part: 'backups', label: 'Save backups',
    description: 'Copies of your saves made before imports, restores and updates.' },
  { part: 'settings', label: 'Game settings',
    description: 'settings.ini and bindings.ini in the data folder. The game uses its defaults next time.' },
]

let loading = false
let loadError: string | undefined

async function refreshStorage(): Promise<void> {
  if (loading) return
  loading = true
  try {
    state.storageInfo = await invoke<StorageInfo>('storage_info')
    loadError = undefined
  } catch (error) {
    loadError = backendText(String(error))
  } finally {
    loading = false
  }
  // Redraw only while Folders is on screen, so nothing else loses focus.
  if (document.querySelector('[data-row-key="storage"]')) views.drawSettingsTabContent()
}

function size(part: StoragePart): number | undefined {
  const info = state.storageInfo
  if (!info) return undefined
  return part === 'all' ? info.total : info.parts.find(p => p.part === part)?.bytes
}

function sizeLabel(bytes: number | undefined): string {
  if (bytes === undefined) return loading ? t('Measuring…') : ''
  return bytes ? formatBytes(bytes) : t('Empty')
}

function deleteButton(part: StoragePart, label: string, danger = false): string {
  const bytes = size(part)
  const disabled = !bytes || !!state.storageBusy || isBusyProcess()
  return `<button type="button" class="btn sm${danger ? ' danger' : ''}" data-action="storage-clear" data-part="${part}"${disabled ? ' disabled' : ''}>
    ${icons.close}<span>${tx(label)}</span>
  </button>`
}

function row(key: string, label: string, description: string, controls: string): string {
  return `<div class="setting-row" data-row-key="${key}">
    <div class="setting-info">
      <span class="setting-label">${tx(label)}</span>
      <p class="setting-desc">${description}</p>
    </div>
    <div class="setting-control-cell">${controls}</div>
  </div>`
}

export function renderStorage(): string {
  if (!state.storageInfo && !loading && !loadError) queueMicrotask(() => void refreshStorage())
  const info = state.storageInfo
  const folder = info?.root ?? info?.dataDir ?? ''
  const where = info
    ? `<code class="storage-path">${esc(folder)}</code><br>${info.root
      ? tx('Kept when VODKA is removed or reinstalled.')
      : tx('Shaders: {0}', info.cacheDir)}`
    : esc(loadError ?? t('Measuring…'))
  const busy = state.storageBusy ? `<span class="setting-desc" role="status">${tx('Deleting…')}</span>` : ''
  return `<div class="adv-section">
    <h3 class="adv-section-title">${tx('Storage')}</h3>
    <div class="flat-rows">
      ${row('storage', 'Data folder', where, `${busy}
        <button type="button" class="btn sm" data-action="storage-open">${icons.folder}<span>${tx('Open folder')}</span></button>
        <button type="button" class="btn sm ghost" data-action="storage-refresh" title="${tx('Measure again')}">${icons.refresh}</button>`)}
      ${parts.map(p => row('storage-' + p.part, p.label,
        `${tx(p.description)} <strong>${esc(sizeLabel(size(p.part)))}</strong>`,
        deleteButton(p.part, 'Delete'))).join('')}
      ${row('storage-all', 'All data',
        `${tx('Saves, backups, settings and every cache. Deleting it cannot be undone.')} <strong>${esc(sizeLabel(size('all')))}</strong>`,
        deleteButton('all', 'Delete all', true))}
    </div>
  </div>`
}

async function clearStorage(part: StoragePart): Promise<void> {
  const label = part === 'all' ? t('All data') : t(parts.find(p => p.part === part)!.label)
  const bytes = size(part) ?? 0
  const lasting = part === 'saves' || part === 'backups' || part === 'all'
  const body = `<p>${tx('Delete {0} ({1}) from the data folder?', label, formatBytes(bytes))}</p>
    ${lasting ? `<p><strong>${tx('Deleted saves cannot be recovered.')}</strong></p>` : ''}`
  if (!await confirmAction(t('Delete {0}?', label), body, t('Delete'))) return
  state.storageBusy = part
  views.drawSettingsTabContent()
  try {
    const freed = await invoke<number>('clear_storage', { part })
    setNotice(t('Deleted {0}. Freed {1}.', label, formatBytes(freed)))
  } catch (error) {
    setNotice(backendText(String(error)), true)
  } finally {
    state.storageBusy = undefined
    state.storageInfo = undefined
    await refreshStorage()
    views.drawSettingsTabContent()
  }
}

export async function runStorageAction(name: string, trigger?: HTMLElement | null): Promise<void> {
  switch (name) {
    case 'storage-open':
      await invoke<void>('open_storage')
      break
    case 'storage-refresh':
      state.storageInfo = undefined
      loadError = undefined
      views.drawSettingsTabContent()
      await refreshStorage()
      break
    case 'storage-clear': {
      const part = trigger?.dataset.part as StoragePart | undefined
      if (part && !state.storageBusy) await clearStorage(part)
      break
    }
  }
}
