import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { createTestingPinia } from './test-pinia'

vi.mock('guess-elo-wasm', () => ({ anonymize: vi.fn() }))

import App from './App.vue'
import ReplayDropzone from './components/ReplayDropzone.vue'
import { useAnonymizerStore } from './stores/anonymizer'

function mountApp() {
  const pinia = createTestingPinia()
  const wrapper = mount(App, { global: { plugins: [pinia] } })
  return { wrapper, store: useAnonymizerStore(pinia) }
}

describe('App', () => {
  it('passes the options on, by default no chat, numbered players and shuffled colours', async () => {
    const { wrapper, store } = mountApp()
    const run = vi.spyOn(store, 'run').mockResolvedValue()
    const file = new File([], 'game.aoe2record')
    const dropzone = wrapper.findComponent(ReplayDropzone)
    dropzone.vm.$emit('file', file)
    expect(run).toHaveBeenLastCalledWith(file, {
      removeChat: true,
      names: 'numbers',
      colors: 'shuffled'
    })

    await wrapper.find('input[type=radio][value=heroes]').setValue()
    await wrapper.find('input[type=radio][value=ordered]').setValue()
    dropzone.vm.$emit('file', file)
    expect(run).toHaveBeenLastCalledWith(file, {
      removeChat: true,
      names: 'heroes',
      colors: 'ordered'
    })
  })

  it('shows the answers and both downloads when done', async () => {
    const { wrapper, store } = mountApp()
    store.status = 'done'
    store.result = {
      replay: new Uint8Array([1]),
      answerTable: {
        header: ['Player', 'Name', '1v1 RM Elo'],
        rows: [
          [
            { text: 'Player 1', link: null },
            { text: 'Hera', link: 'https://www.aoe2insights.com/user/199325/' },
            { text: '1153 (rank 13633)', link: null }
          ],
          [
            { text: 'Player 2', link: null },
            { text: 'Some AI', link: null },
            { text: '1113 (rank 15701)', link: null }
          ]
        ],
        rated: true
      },
      answerMarkdown: '# answers',
      fileStem: 'guess-the-elo-abc123'
    }
    await wrapper.vm.$nextTick()

    expect(wrapper.text()).toContain('Done: guess-the-elo-abc123')
    expect(wrapper.find('[data-testid=download-replay]').exists()).toBe(true)
    expect(wrapper.find('[data-testid=download-answers]').exists()).toBe(true)
    const cells = wrapper.findAll('[data-testid=answers] td').map((td) => td.text())
    expect(cells).toEqual([
      'Player 1',
      'Hera',
      '1153 (rank 13633)',
      'Player 2',
      'Some AI',
      '1113 (rank 15701)'
    ])
    const links = wrapper.findAll('[data-testid=answers] a')
    expect(links.map((a) => [a.text(), a.attributes('href')])).toEqual([
      ['Hera', 'https://www.aoe2insights.com/user/199325/']
    ])
  })

  it('shows the error', async () => {
    const { wrapper, store } = mountApp()
    store.status = 'error'
    store.fileName = 'game.aoe2record'
    store.error = 'not a readable replay: bad magic'
    await wrapper.vm.$nextTick()

    expect(wrapper.find('[role=alert]').text()).toBe(
      'Could not anonymize game.aoe2record: not a readable replay: bad magic'
    )
    expect(wrapper.find('[data-testid=answers]').exists()).toBe(false)
  })

  it('disables the dropzone while working', async () => {
    const { wrapper, store } = mountApp()
    store.status = 'working'
    store.fileName = 'game.aoe2record'
    await wrapper.vm.$nextTick()

    expect(wrapper.find('[data-testid=replay-input]').attributes('disabled')).toBeDefined()
    expect(wrapper.find('[role=status]').text()).toBe('Anonymizing game.aoe2record…')
  })
})
