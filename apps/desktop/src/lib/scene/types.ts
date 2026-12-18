// The whole contract of the artwork. Nothing else crosses into the renderer:
// no responses, response times, participant identifiers, scores or consent
// records. The same inputs always produce the same art.

/** A public scene name derived from the phase alone. */
export type SceneKey = 'arrival' | 'consent' | 'chapter' | 'reveal' | 'gallery' | 'neutral';

/** Where the artwork rectangle sits on the page. */
export type ArtLayout = 'hero' | 'aside' | 'side' | 'corner' | 'none';

export type Motion = 'full' | 'reduced';

/** `still` draws a local 2D picture and never initializes WebGL. */
export type Quality = 'standard' | 'enhanced' | 'still';

export interface SceneInput {
  scene: SceneKey;
  /** Public chapter number 1–12, or 0 when the scene has no chapter. */
  chapter: number;
  motion: Motion;
  quality: Quality;
}
