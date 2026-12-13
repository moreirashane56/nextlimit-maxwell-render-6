<h1 align="center">Nextlimit Maxwell Render 6 - Spectral Ray Tracing Engine on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Nextlimit Maxwell Render 6 - spectral renderer, GPU global illumination, physically based lighting, Windows 3D rendering</i></p>

<p align="center"><img src="./assets/cover.png" alt="Nextlimit Maxwell Render 6 on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Open the Setup Guide</h2>

<p align="center">
  <a href="https://moreirashane56.github.io/nextlimit-maxwell-render-6/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Maxwell Render 6 is a spectral render engine that simulates real light physics instead of faking it.
* Drop in a scene, set a camera, and hit render to get physically accurate global illumination.
* Expect a progressive render that refines in passes, with GPU acceleration cutting wait time on heavy scenes.

## First 3 clicks

1. Launch Maxwell Render and click **File > Open** to load a scene from the sample projects folder.
2. Click the **Camera** tab, then **New Camera**, and drag the viewport to frame your shot.
3. Press **F5** (or click **Render**) to start the render and watch passes accumulate in the viewport.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New scene |
| Ctrl+O | Open scene |
| Ctrl+S | Save scene |
| F5 | Start render |
| F6 | Pause or resume render |
| F7 | Open Multilight panel |
| F9 | Open Fire preview |
| F11 | Toggle fullscreen viewport |
| Ctrl+Shift+C | Create new camera |
| Ctrl+R | Open render options |

## Next steps

* **Multilight lighting** - Adjust individual light intensities after the render finishes and save alternate exposures.
* **Material editor** - Assign measured or custom materials to surfaces and preview reflectance in the Fire window.
* **Network rendering** - Add a second machine as a render node to split frames across the network.

## FAQ
​
### How does Maxwell differ from a rasterizer or biased renderer?
Maxwell traces light physically and converges over time, so noise clears gradually and lighting stays accurate at any camera angle without light baking.
​
### Can I change exposure and light levels after rendering?
Yes. Multilight stores each emitter separately, letting you rebalance lights and exposure in the saved image without re-rendering.

### What file formats can Maxwell Render open?
It imports common 3D scene formats and native Maxwell MXS files, and exports to EXR, HDR, PNG, and TGA for post-production.

## Notes

Maxwell Render is a product of Nextlimit Technologies. Windows, GitHub, and other names mentioned are trademarks of their respective owners. This page is an informational quick-start and is not affiliated with Nextlimit.

<!-- m:da59b5faa0 -->
