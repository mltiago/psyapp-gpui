# Design System — PsyApp (`gpui-kit` · Material Design 3 Clinical)

> Layer 3 bedrock for visual design. Every agent editing `src/` UI screens MUST read this file alongside `gpui-kit-design-guides` before writing layout or color code.

## 1. Aesthetic Direction

PsyApp is a calm, trustworthy, distraction-free desktop workspace for mental health clinicians — grounded in **Material Design 3 (M3)** tonal surfaces, crisp hierarchy, and generous breathing room.

## 2. Color Tokens (Tonal M3 — NO Purple / Indigo)

| Token | Light Mode | Dark Mode | Usage |
|-------|------------|-----------|-------|
| `primary` | `#0F6A6E` (Deep Teal) | `#6DC9CC` | Primary actions, active nav indicator, focus ring |
| `on_primary` | `#FFFFFF` | `#063235` | Text/icons on primary controls |
| `surface` | `#F7F9F8` (Warm Off-White) | `#111616` (Soft Slate) | App background & reading canvas |
| `surface_container` | `#EDF2F0` | `#192020` | Sidebar, grouped sections, subtle cards |
| `outline` | `#C7D1CE` | `#2F3A3A` | 1px subtle dividers & borders |
| `error` | `#B3261E` | `#F2B8B5` | Access denied, conflicts, destructive warnings |
| `success` | `#1E6B43` | `#8FD3AC` | Settled payments, verified backups |

## 3. Typography, Shape & Density

- **Scale (M3 desktop-adapted):** Title `20px` semibold, Section `14px` medium, Body `14px` regular (relaxed line height for `Records`), Metadata `12px` muted.
- **Tabular Numerals:** Required for `Schedule` times and `Billing` amounts.
- **Corner Radius (M3):** `8px` buttons/inputs, `12px` cards/list containers, `16px` dialogs/sheets/Lock Screen card.
- **Elevation:** Prefer tonal surface contrast + `1px` `outline` borders over heavy drop shadows.

## 4. Explicit Anti-Patterns (PROHIBITED)

- **NO purple, violet, or indigo accents** (e.g., `#6750A4`, `#7C3AED`, `#8B5CF6`, `#6366F1`, `#A855F7`, `#9333EA`). Enforced automatically by `_tools/verify.sh`.
- **NO neon gradients or excessive glassmorphism.**
- **NO oversized empty KPI hero cards** or cluttered dashboards on `Records`.
- **NO technical crypto jargon** exposed as raw internal errors in clinician-facing copy.
