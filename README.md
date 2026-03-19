# Rust Chart

> **Summary:**
Rust Chart adopts a dual-layer architecture: Core Chart provides universal 2D/3D drawing capabilities, while App Chart builds on Core Chart to deliver specialized charts for all 33 SCIcoRS simulation phases. This design fully decouples rendering from simulation logic and supports both desktop and WASM/Web platforms.

---

## Project Name

**Rust Chart**

---

## Positioning

A high-performance chart library built on custom Rust Widgets, supporting WASM/Web/Desktop cross-platform deployment with a dual-layer architecture. Serves as the unified visualization foundation for the SCIcoRS all-discipline simulation kernel.

---

## Core Architecture

### Dual-Layer Structure

- **Core Chart (Base Layer):**
  - Purely generic, no business logic, no simulation dependencies
  - Provides only fundamental drawing capabilities

- **App Chart (Application Layer):**
  - Tailored for SCIcoRS 33-phase simulation
  - Does not draw directly; only calls Core Chart
  - Offers ready-to-use professional simulation charts

---

## Roadmap Overview

- **Stage 1:** Core Chart Base Architecture Setup
- **Stage 2:** Core Chart 2D Basic Chart Implementation
- **Stage 3:** Core Chart Axes, Styles, Interaction
- **Stage 4:** Core Chart 3D Chart Foundation
- **Stage 5:** App Chart Architecture & Data Adapter Layer
- **Stage 6:** App Chart Electrical/Control/Signal Charts
- **Stage 7:** App Chart Mechanics/Thermal/Fluid Charts
- **Stage 8:** App Chart Biology/Chemical/Cell Charts
- **Stage 9:** App Chart Astronomy/Orbit/Quantum Charts
- **Stage 10:** WASM Compilation, Web Output, Performance Optimization

---

## Features by Stage

### Stage 1: Core Chart Base Architecture
- Modular crate structure (`rs_chart`)
- Rust Widgets, wgpu, math, utils
- Data structures: Point2D, Point3D, Series, Chart, Canvas
- Rendering pipeline: Data → Layout → Drawing → Interaction

### Stage 2: Core Chart 2D Basic Charts
- Line Chart
- Scatter Plot
- Bar/Column Chart
- Histogram
- Area/Stacked Area Chart
- Pie/Donut Chart
- Box Plot
- Error Bar Chart
- Heatmap
- Contour Plot
- Vector Field Chart
- Streamline Chart
- Interval Band Chart
- Radar/Polar Chart

### Stage 3: Core Chart Axes, Styles, Interaction
- Linear/Log/Time/Category axes
- Dual/multi-axis support
- Ticks, labels, units, scientific notation
- Line, point, fill, opacity styling
- Color mapping (rainbow, grayscale, fire, blue-red)
- Legends, titles, annotations
- Zoom, pan, box zoom
- Hover tooltips
- Curve show/hide
- Reset view

### Stage 4: Core Chart 3D Charts
- 3D coordinate system
- 3D scatter plot
- 3D line/trajectory chart
- 3D surface chart
- 3D scalar field cloud chart
- 3D vector field chart
- 3D rotation/pan/zoom interaction

### Stage 5: App Chart Architecture
- `rs_chart::app` module
- Simulation data structure reception
- Data conversion to Core Chart format
- Fixed configuration encapsulation (title, axes, units, colors)
- Unified interface: create_iv_curve, create_bode_plot, create_orbit_2d, etc.

### Stage 6: App Chart — Electrical/Control/Signal
- IV characteristic curve
- CV characteristic curve
- Bode plot (magnitude & phase)
- Nyquist plot
- Step/pulse response
- FFT spectrum chart
- Waterfall chart (time-frequency)
- Eye diagram
- Digital timing chart
- S-parameter curve
- Power/energy curve

### Stage 7: App Chart — Mechanics/Thermal/Fluid
- Stress–strain curve
- Force–displacement curve
- Displacement/velocity/acceleration curve
- Modal shape curve
- Temperature field curve / heatmap
- Pressure, flow rate curve
- Concentration/density field heatmap
- Streamline chart, vector field chart

### Stage 8: App Chart — Biology/Chemical/Cell
- Cell growth curve
- Cell activity curve
- Nutrient consumption curve
- pH variation curve
- Dissolved oxygen (DO) curve
- Reaction rate, conversion rate curve
- Temperature/stirring/aeration timing curve

### Stage 9: App Chart — Astronomy/Orbit/Quantum
- 2D orbit trajectory chart
- 3D orbit trajectory chart
- Orbit radius/distance–time curve
- Velocity/acceleration curve
- Energy curve (kinetic/potential/total)
- Ephemeris data chart
- Quantum state probability curve
- Phase diagram

### Stage 10: Cross-Platform & WASM & Output
- Cross-platform rendering via Rust Widgets
- WASM compilation for browser
- Export: PNG/JPG, SVG, CSV/JSON
- Performance: Large data curves (100,000+ points), real-time refresh, incremental append, multithreaded preprocessing

---

## Layer Call Relationship

```
SCIcoRS 33-phase simulation modules
          ↓
App Chart (application layer: professional chart encapsulation)
          ↓
Core Chart (base layer: generic drawing engine)
          ↓
Rust Widgets + WASM/Web + Desktop
```

---

## One-Sentence Summary

Rust Chart adopts a dual-layer architecture: Core Chart provides universal 2D/3D drawing capabilities, while App Chart builds on Core Chart to deliver specialized charts for all 33 SCIcoRS simulation phases. This design fully decouples rendering from simulation logic and supports both desktop and WASM/Web platforms.
