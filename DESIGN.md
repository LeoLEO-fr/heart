<!-- generated-by: gsd-doc-writer -->
# Pulse Atlas Design
## 1. Product and Experience
Pulse Atlas is an offline, native educational simulator for exploring pulmonary and systemic circulation. The interface should feel calm, precise, and welcoming even while presenting dense 3D anatomy and live physiological data.
The design is inspired by Zen Browser's visual language: warm neutrals, generous spacing, soft geometry, restrained typography, and a few bright biological colors. It must remain practical for scientific exploration rather than becoming a decorative product page.
### Product principles
- **Reveal complexity gradually.** Start with a clear 3D workspace and mode navigation. Keep advanced physiology and reference data in expandable controls.
- **One subject, one visual hierarchy.** The anatomy viewport is the primary surface; panels support, rather than compete with, it.
- **Make state visible.** Active modes, selected structures, circuit emphasis, pause state, and data direction must be unambiguous.
- **Stay calm under motion.** Flow, heart motion, and chart updates are purposeful and continuous. Interface transitions are short and subtle.
- **Preserve scientific trust.** Use consistent units, clear labels, restrained accents, and neutral explanatory copy. Never imply clinical or diagnostic use.
- **Work identically in space and density.** The desktop app and any future web shell use the same tokens, components, and interaction language.
### Audience and tone
The primary audience is students, educators, and technically curious learners. Copy should be direct, neutral, and educational.
Use terms such as "Explore," "Isolate," "Follow flow," "Reset simulation," and "Presentation mode." Avoid marketing superlatives and clinical urgency. The interface may use compact Russian, Greek, and English labels; copy must remain translatable and avoid embedded layouts.
---
## 2. Visual Direction
### Overall mood
The visual system combines a dark scientific instrument with Zen's warm, paper-like softness:
- Deep blue-black surfaces keep detailed 3D anatomy legible.
- Soft blue-gray panels separate controls without heavy borders.
- Warm coral is reserved for accents and oxygen-rich states.
- Teal is the primary interactive and live-state color.
- Oxygen-poor flow is blue and oxygen-rich flow is coral, matching the existing physiology convention.
- Corners are gently rounded but never inflated or toy-like.
This is not a bright glassmorphism interface. Blurs, gradients, and shadows should be used sparingly so they do not obscure geometry or reduce contrast.
### Existing color tokens
The shipped palette lives in `app/src/theme.rs` and follows iOS 18 system colors. This description supersedes the pre-0.1.9 palette stated earlier in this section. Dark theme (`dark()`):
| Token | Hex | iOS source | Use |
| --- | --- | --- | --- |
| `Background` | `#000000` | systemBackground | App canvas |
| `Panel` | `#1C1C1E` | secondarySystemBackground | Floating chrome panels (nav, sidebar, monitor) |
| `Surface` | `#2C2C2E` | tertiarySystemBackground | Cards, tiles, and recessed controls |
| `Border / divider` | `#3A3A3C` | systemGray4 divider | Dividers and focus boundaries |
| `Text` | `#FFFFFF` | label | Headings, labels, and primary values |
| `Secondary text` | `#98989E` | secondaryLabel | Supporting labels and descriptions |
| `Accent` | `#0A84FF` | systemBlue | Active state, live data, selections, and primary actions |
| `Coral` | `#FF453A` | systemRed | Oxygen-rich state |
| `Blue` | `#64A2FF` | derived, lightened off the accent blue | Oxygen-poor flow |
| `Chart` | `#101012` | derived | Recessed ECG canvas |
Corner radius is 16 on every surface in both themes. Selection and active surfaces have no dedicated hex of their own: the UI renders the accent at 20% over the background (`accent.gamma_multiply(0.2)`) so the canvas shows through, which replaces the old fixed "Active surface" color.
For a web adaptation, map these to CSS custom properties or an egui theme layer (the token names are generic):
```text
--pa-bg
--pa-panel
--pa-surface
--pa-edge
--pa-text
--pa-text-muted
--pa-accent
--pa-coral
--pa-blue
--pa-chart
--pa-active  /* accent at 20% over the background */
```
### Light theme
The light theme ships alongside the dark one in `theme.rs` (`light()`) and follows the iOS 18 grouped-gray scheme rather than inverting dark colors.
- Canvas: `#F2F2F7` systemGroupedBackground
- Panels and cards: `#FFFFFF` secondarySystemGroupedBackground
- Surface fills: `#E8E8ED`
- Divider: `#D1D1D6` separator
- Text: `#000000` label; secondary text `#8E8E93` systemGray
- Accent: `#007AFF` systemBlue, with the same accent-at-20% selection fill
- Coral: `#FF3B30` systemRed; blue: `#4D9FFF`
- Chart canvas: `#F0F0F5`
Light mode should remain clinically neutral and may be used for instructional presentations. 3D anatomy should retain enough contrast with the light surface; do not reduce vessel or label contrast to preserve a trendy wash.
