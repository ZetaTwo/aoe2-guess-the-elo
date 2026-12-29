import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

const anonymize = vi.fn()
vi.mock('guess-elo-wasm', () => ({ anonymize: (...args: unknown[]) => anonymize(...args) }))

import { useAnonymizerStore } from './anonymizer'

const table = { header: ['Player'], rows: [[{ text: 'Player 1', link: null }]], rated: true }

function replayFile(name = 'game.aoe2record') {
  return new File([new Uint8Array([1, 2, 3])], name)
}

describe('anonymizer store', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    anonymize.mockReset()
  })

  it('anonymizes a replay with the chosen options and a random seed', async () => {
    const free = vi.fn()
    anonymize.mockReturnValue({
      replay: new Uint8Array([9]),
      answerTable: table,
      answerMarkdown: '# answers',
      fileStem: 'guess-the-elo-abc123',
      free
    })
    const store = useAnonymizerStore()
    await store.run(replayFile(), { removeChat: false, names: 'heroes', colors: 'shuffled' })

    expect(store.status).toBe('done')
    expect(store.result).toEqual({
      replay: new Uint8Array([9]),
      answerTable: table,
      answerMarkdown: '# answers',
      fileStem: 'guess-the-elo-abc123'
    })
    const [data, options] = anonymize.mock.calls[0]!
    expect(data).toEqual(new Uint8Array([1, 2, 3]))
    expect(options).toMatchObject({ removeChat: false, names: 'heroes', colors: 'shuffled' })
    expect(typeof options.seed).toBe('number')
    expect(free).toHaveBeenCalled()
  })

  it('reports the anonymizer error', async () => {
    anonymize.mockImplementation(() => {
      throw new Error('not a readable replay: bad magic')
    })
    const store = useAnonymizerStore()
    await store.run(replayFile(), { removeChat: true, names: 'heroes', colors: 'shuffled' })

    expect(store.status).toBe('error')
    expect(store.error).toBe('not a readable replay: bad magic')
    expect(store.result).toBeNull()
  })

  it('refuses a file that is not an aoe2record', async () => {
    const store = useAnonymizerStore()
    await store.run(replayFile('notes.txt'), { removeChat: true, names: 'heroes', colors: 'shuffled' })

    expect(store.status).toBe('error')
    expect(store.error).toBe('choose an .aoe2record replay file')
    expect(anonymize).not.toHaveBeenCalled()
  })
})
