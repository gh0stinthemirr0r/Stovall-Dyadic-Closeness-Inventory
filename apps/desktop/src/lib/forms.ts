// The manual route. Independent of the session engine on purpose: a person
// choosing paper never has to start a digital assessment, and the blank forms
// stay reachable even if the engine cannot start.

import type { BlankForm, BlankFormResult } from './ipc/types';

export type BlankFormAccess =
  /** The site links to the bundled file, byte for byte. */
  | { kind: 'link'; href: string; download: string }
  /** The desktop app writes a fresh blank copy to a place the user picks. */
  | { kind: 'save'; save: () => Promise<BlankFormResult> };

export async function blankForms(): Promise<Record<BlankForm, BlankFormAccess>> {
  if (__SHELL__ === 'tauri') {
    const { invoke } = await import('@tauri-apps/api/core');
    const save = (form: BlankForm) => async (): Promise<BlankFormResult> => {
      try {
        return await invoke<BlankFormResult>('save_blank_form', { form });
      } catch {
        return 'failed';
      }
    };
    return {
      questionnaire: { kind: 'save', save: save('questionnaire') },
      guide: { kind: 'save', save: save('guide') },
    };
  }
  const [questionnaire, guide] = await Promise.all([
    import('$repo/02_Forms/Personal_Questionnaire.pdf?url'),
    import('$repo/02_Forms/Paper_Scoring_and_Conversation.pdf?url'),
  ]);
  return {
    questionnaire: { kind: 'link', href: questionnaire.default, download: 'Personal_Questionnaire.pdf' },
    guide: { kind: 'link', href: guide.default, download: 'Paper_Scoring_and_Conversation.pdf' },
  };
}
