# Interface direction — Sphere-inspired caption overlay

The visual direction is inspired by the mood and material language of the Dribbble concept “Sphere — AI Assistant” by AmazingUI. This is a reference for visual direction, not an instruction to copy its artwork or exact composition.

## Product goal

A compact, always-on-top Windows overlay that feels like a calm, ambient AI assistant while keeping translated captions immediately readable. The caption is the primary content; the sphere is the visual identity and status indicator.

## Visual language

- Near-black / deep charcoal translucent surfaces.
- One central iridescent 3D sphere with soft violet, electric blue, cyan, and restrained magenta highlights.
- Subtle glass-like blur, soft bloom, and thin low-contrast borders.
- Avoid dense dashboards, excessive gradients, and distracting animation.
- Use a Persian-capable font (Vazirmatn preferred) and correct RTL shaping/alignment.

## Overlay layout

1. **Header:** small app label, current state (Listening / Processing / Paused), and compact controls for pinning, settings, and closing.
2. **Sphere:** prominent but not oversized; centered above or beside the caption area. It must not obscure text.
3. **Caption panel:** translucent dark glass panel beneath the sphere.
   - English source text: smaller, muted, optional/collapsible.
   - Persian translation: larger, high-contrast, right-aligned, RTL.
   - Keep recent lines visible with a clear current-line emphasis.
4. **Footer:** subtle system-audio activity indicator and optional clear/export action.

## Sphere states

- Idle: slow, low-amplitude movement; dim violet/blue glow.
- Listening: gentle pulse reacting to input audio level.
- Transcribing: slightly brighter blue/cyan highlights.
- Translating: brief violet/magenta accent.
- Error / no audio: static, subdued appearance plus a readable status message.

Animation must be restrained and must never reduce caption readability or consume significant CPU/GPU. Provide a reduced-motion option.

## Interaction and usability

- Default to a compact overlay; allow resizing and a text-only mode.
- Always-on-top and click-through behavior should be configurable, not forced.
- Support opacity and caption font-size controls.
- Preserve text contrast and avoid using glow behind the caption text.
- Keep the translated Persian line visually dominant; English is secondary.
- The overlay should remain usable over bright and dark applications.

## Rust implementation direction

- Build the native application and UI in Rust, with Slint as the first UI framework to prototype.
- Validate Windows transparency, always-on-top behavior, input passthrough, and Persian RTL shaping before designing the full screen.
- Keep sphere rendering isolated from caption rendering so the visual effect can be simplified or disabled on low-power systems.
- Start with a static sphere placeholder and a functional caption panel. Add animation only after audio capture, ASR, and translation work reliably.
- Do not bundle copyrighted Dribbble artwork. Create original sphere artwork / shader treatment or use a properly licensed asset.
