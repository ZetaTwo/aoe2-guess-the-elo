import { ref } from 'vue'
import { defineStore } from 'pinia'
import { anonymize } from 'guess-elo-wasm'

/** A table cell (the library's `Cell`): a player's name links to their profile. */
export interface AnswerCell {
  text: string
  link: string | null
}

/** The answers as a table (the library's `AnswerTable`). */
export interface AnswerTable {
  header: string[]
  rows: AnswerCell[][]
  rated: boolean
}

export interface AnonymizeResult {
  replay: Uint8Array
  answerTable: AnswerTable
  answerMarkdown: string
  fileStem: string
}

/** The human players' names (the library's `Names`): `Player N` or random heroes. */
export type PlayerNames = 'numbers' | 'heroes'

/** The player colours (the library's `Colors`); `ordered` is by player number. */
export type PlayerColors = 'original' | 'shuffled' | 'ordered'

export interface AnonymizeOptions {
  removeChat: boolean
  names: PlayerNames
  colors: PlayerColors
}

function randomSeed(): number {
  return crypto.getRandomValues(new Uint32Array(1))[0]!
}

/** Lets the page paint "Anonymizing…" before the (synchronous) anonymizer blocks it. */
function nextFrame(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0))
}

export const useAnonymizerStore = defineStore('anonymizer', () => {
  const status = ref<'idle' | 'working' | 'done' | 'error'>('idle')
  const result = ref<AnonymizeResult | null>(null)
  const error = ref<string | null>(null)
  const fileName = ref<string | null>(null)

  async function run(file: File, options: AnonymizeOptions) {
    status.value = 'working'
    result.value = null
    error.value = null
    fileName.value = file.name
    try {
      if (!file.name.toLowerCase().endsWith('.aoe2record')) {
        throw new Error('choose an .aoe2record replay file')
      }
      const data = new Uint8Array(await file.arrayBuffer())
      await nextFrame()
      const output = anonymize(data, { ...options, seed: randomSeed() })
      result.value = {
        replay: output.replay,
        answerTable: output.answerTable as AnswerTable,
        answerMarkdown: output.answerMarkdown,
        fileStem: output.fileStem
      }
      output.free()
      status.value = 'done'
    } catch (err) {
      error.value = err instanceof Error ? err.message : String(err)
      status.value = 'error'
    }
  }

  return { status, result, error, fileName, run }
})
