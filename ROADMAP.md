# Rust Chart · Dual-Layer Architecture · Complete Roadmap

> **Summary:**  
Rust Chart adopts a dual-layer architecture: Core Chart provides universal 2D/3D drawing capabilities, while App Chart builds on Core Chart to deliver specialized charts for all 33 SCIcoRS simulation phases. This design fully decouples rendering from simulation logic and supports both desktop and WASM/Web platforms.

---

## 1. Project Name

**Rust Chart**

---

## 2. Positioning

A high-performance chart library built on custom Rust Widgets, supporting WASM/Web/Desktop cross-platform deployment with a dual-layer architecture. Serves as the unified visualization foundation for the SCIcoRS all-discipline simulation kernel.

---

## 3. Core Architecture (Dual-Layer)

### 3.1 Strict Separation of Two Layers

- **Core Chart (Base Layer):**
  - Purely generic, no business logic, no simulation dependencies
  - Provides only fundamental drawing capabilities

- **App Chart (Application Layer):**
  - Tailored for SCIcoRS 33-phase simulation
  - Does not draw directly; only calls Core Chart
  - Offers ready-to-use professional simulation charts

---

## 4. Roadmap Overview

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

## 5. Detailed Roadmap (Development-Ready)

### Stage 1: Core Chart Base Architecture

**Goal:** Build a minimal viable chart engine

- **Project Structure:**  
  - `rs_chart` as a standalone crate
- **Dependencies:**  
  - Rust Widgets, wgpu, math, utils
- **Core Modules:**  
  - `core`: Data structures, configuration
  - `render`: Rendering scheduler
  - `layout`: Layout system
  - `theme`: Theme system
- **Basic Data Structures:**  
  - `Point2D` / `Point3D`
  - `Series` (single curve/dataset)
  - `Chart` (single chart)
  - `Canvas` (drawing canvas)
- **Rendering Flow:**  
  - Data → Layout → Drawing → Interaction

---

### Stage 2: Core Chart 2D Basic Charts (Fully Generic)

**Goal:** Implement all fundamental chart types for flexible composition

- Line Chart
- Scatter Plot
- Bar Chart / Column Chart
- Histogram
- Area Chart / Stacked Area Chart
- Pie Chart / Donut Chart
- Box Plot
- Error Bar Chart
- Heatmap
- Contour Plot
- Vector Field Chart
- Streamline Chart
- Interval Band Chart
- Radar Chart / Polar Chart

**Principle:**  
Only draw charts; do not concern with domain-specific data.

---

### Stage 3: Core Chart Axes, Styles, Interaction

**Goal:** Make charts usable, visually appealing, and interactive

- **Axis System:**
  - Linear / Logarithmic / Time / Category axes
  - Dual Y axes, multi-axis support
  - Ticks, labels, units, scientific notation
- **Style System:**
  - Lines, points, fills, opacity
  - Color mapping (rainbow, grayscale, fire, blue-red)
  - Legends, titles, annotations
- **Interaction System:**
  - Zoom, pan, box zoom
  - Hover tooltips
  - Curve show/hide
  - Reset view

---

### Stage 4: Core Chart 3D Charts

**Goal:** Support astronomy, fluid, and field simulations

- 3D Coordinate System
- 3D Scatter Plot
- 3D Line/Trajectory Chart
- 3D Surface Chart
- 3D Scalar Field Cloud Chart
- 3D Vector Field Chart
- 3D Rotation/Pan/Zoom Interaction

---

### Stage 5: App Chart Architecture (Application Layer Entry)

**Goal:** Build the dedicated upper layer for SCIcoRS

- **Module:**  
  - `rs_chart::app`
- **Responsibilities:**
  - Receive simulation data structures
  - Convert to Core Chart-compatible data
  - Encapsulate fixed configurations (title, axes, units, colors)
- **Unified External Interface:**
  - `create_iv_curve()`
  - `create_bode_plot()`
  - `create_orbit_2d()`
  - ...and more

---

### Stage 6: App Chart — Electrical / Control / Signal

**For SCIcoRS circuit, chip, control, signal phases**

- IV Characteristic Curve
- CV Characteristic Curve
- Bode Plot (Magnitude & Phase)
- Nyquist Plot
- Step Response / Pulse Response
- FFT Spectrum Chart
- Waterfall Chart (Time-Frequency)
- Eye Diagram
- Digital Timing Chart
- S-Parameter Curve
- Power/Energy Curve

---

### Stage 7: App Chart — Mechanics / Thermal / Fluid

**For structure, thermal, fluid, multi-body dynamics**

- Stress–Strain Curve
- Force–Displacement Curve
- Displacement/Velocity/Acceleration Curve
- Modal Shape Curve
- Temperature Field Curve / Heatmap
- Pressure, Flow Rate Curve
- Concentration/Density Field Heatmap
- Streamline Chart, Vector Field Chart

---

### Stage 8: App Chart — Biology / Chemical / Cell

**For cell culture, biochemical reaction, nutrition, metabolism**

- Cell Growth Curve
- Cell Activity Curve
- Nutrient Consumption Curve
- pH Variation Curve
- Dissolved Oxygen (DO) Curve
- Reaction Rate, Conversion Rate Curve
- Temperature/Stirring/Aeration Timing Curve

---

### Stage 9: App Chart — Astronomy / Orbit / Quantum

**For astronomy, satellite, orbit, quantum simulation**

- 2D Orbit Trajectory Chart
- 3D Orbit Trajectory Chart
- Orbit Radius/Distance–Time Curve
- Velocity/Acceleration Curve
- Energy Curve (Kinetic/Potential/Total)
- Ephemeris Data Chart
- Quantum State Probability Curve
- Phase Diagram

---

### Stage 10: Cross-Platform & WASM & Output

**Goal:** Enable charts on desktop and web

- Cross-platform rendering via Rust Widgets
- WASM compilation for browser execution
- Export support:
  - PNG / JPG
  - SVG
  - CSV / JSON data
- Performance Optimization:
  - Large data curves (100,000+ points)
  - Real-time refresh, incremental append
  - Multithreaded preprocessing

---

## 6. Layer Call Relationship (Minimal Expression)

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

## 7. One-Sentence Summary (for Roadmap Top)

Rust Chart adopts a dual-layer architecture: Core Chart provides universal 2D/3D drawing capabilities, while App Chart builds on Core Chart to deliver specialized charts for all 33 SCIcoRS simulation phases. This design fully decouples rendering from simulation logic and supports both desktop and WASM/Web platforms.

---

If you need, I can help export this roadmap as SCIcoRS-R.
