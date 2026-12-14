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
| Token | Hex | Use |
| --- | --- | --- |
| `Background` | `#0C131E` | App canvas and primary surface |
| `Surface` | `#141F2E` | Cards, toolbar tiles, and controls |
| `Border / divider` | `#243345` | Dividers, inactive tracks, and focus boundaries |
| `Text` | `#E7EFFA` | Headings, labels, and primary values |
| `Secondary text` | `#93A7BF` | Supporting labels and descriptions |
| `Teal` | `#3BDFC7` | Active state, live data, selections, and primary actions |
| `Coral` | `#FF5769` | Oxygen-rich or warm alert state |
| `Blue` | `#4E9AFF` | Oxygen-poor flow |
| `Active surface` | `#13393D` | Selected card or live control state |
For a web adaptation, map these to CSS custom properties or an egui theme layer:
```text
--pa-bg
--pa-surface
--pa-edge
--pa-text
--pa-text-muted
--pa-accent
--pa-coral
--pa-blue
--pa-active
```
### Light theme
A light theme is optional but should follow the same hierarchy rather than simply inverting dark colors.
- Warm paper: `#F2F0E3`
- Ink: `#2E2E2E`
- Coral accent: `#F76F53`
- Blue accent: `#6287F5`
- Green accent: `#63F78B`
Light mode should remain clinically neutral and may be used for instructional presentations. 3D anatomy should retain enough contrast with the warm surface; do not reduce vessel or label contrast to preserve a trendy wash.
