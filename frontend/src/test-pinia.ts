import { createPinia, setActivePinia } from 'pinia'

/** A fresh, active Pinia for one component test. */
export function createTestingPinia() {
  const pinia = createPinia()
  setActivePinia(pinia)
  return pinia
}
