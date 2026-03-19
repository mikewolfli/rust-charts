# TODO.md

This TODO list is generated from ROADMAP.md. Each item includes Core Features, Basic Features, and Advance Features. All features are marked as incomplete. The list follows the highest standards for chart libraries and simulation visualization.

---

## Stage 1: Core Chart Base Architecture

### Core Features
- [ ] Modular crate structure (`rs_chart`)
- [ ] Data structure definitions (Point2D, Point3D, Series, Chart, Canvas)
- [ ] Rendering pipeline (Data → Layout → Drawing → Interaction)
- [ ] Integration with Rust Widgets, wgpu

### Basic Features
- [ ] Layout system
- [ ] Theme system
- [ ] Configuration management
- [ ] Utility functions for math and rendering

### Advance Features
- [ ] Extensible plugin architecture
- [ ] Customizable rendering scheduler
- [ ] Support for future 3D and WASM extensions

---

## Stage 2: Core Chart 2D Basic Charts

### Core Features
- [ ] Line Chart
- [ ] Scatter Plot
- [ ] Bar/Column Chart
- [ ] Histogram
- [ ] Area Chart / Stacked Area Chart
- [ ] Pie/Donut Chart
- [ ] Box Plot
- [ ] Error Bar Chart
- [ ] Heatmap
- [ ] Contour Plot
- [ ] Vector Field Chart
- [ ] Streamline Chart
- [ ] Interval Band Chart
- [ ] Radar/Polar Chart

### Basic Features
- [ ] Generic chart composition
- [ ] Data validation and normalization
- [ ] Chart type switching

### Advance Features
- [ ] High-performance rendering for large datasets
- [ ] Custom chart type registration
- [ ] Animation support

---

## Stage 3: Core Chart Axes, Styles, Interaction

### Core Features
- [ ] Linear, Logarithmic, Time, Category axes
- [ ] Dual/multi-axis support
- [ ] Ticks, labels, units, scientific notation

### Basic Features
- [ ] Line, point, fill, opacity styling
- [ ] Color mapping (rainbow, grayscale, fire, blue-red)
- [ ] Legends, titles, annotations

### Advance Features
- [ ] Interactive zoom, pan, box zoom
- [ ] Hover tooltips
- [ ] Curve show/hide
- [ ] Reset view
- [ ] Accessibility support (keyboard, screen reader)

---

## Stage 4: Core Chart 3D Charts

### Core Features
- [ ] 3D coordinate system
- [ ] 3D scatter plot
- [ ] 3D line/trajectory chart
- [ ] 3D surface chart
- [ ] 3D scalar field cloud chart
- [ ] 3D vector field chart

### Basic Features
- [ ] 3D rotation, pan, zoom interaction
- [ ] 3D axis labeling
- [ ] 3D legend and annotation

### Advance Features
- [ ] Real-time 3D rendering
- [ ] Large-scale 3D data support
- [ ] Export 3D charts to standard formats (GLTF, OBJ)

---

## Stage 5: App Chart Architecture & Data Adapter Layer

### Core Features
- [ ] `rs_chart::app` module
- [ ] Simulation data structure reception
- [ ] Data conversion to Core Chart format

### Basic Features
- [ ] Fixed configuration encapsulation (title, axes, units, colors)
- [ ] Unified interface (e.g., create_iv_curve, create_bode_plot, create_orbit_2d)

### Advance Features
- [ ] Custom adapter for new simulation types
- [ ] Automated configuration generation
- [ ] Error handling and reporting

---

## Stage 6: App Chart Electrical/Control/Signal Charts

### Core Features
- [ ] IV characteristic curve
- [ ] CV characteristic curve
- [ ] Bode plot (magnitude & phase)
- [ ] Nyquist plot
- [ ] Step/pulse response
- [ ] FFT spectrum chart
- [ ] Waterfall chart (time-frequency)
- [ ] Eye diagram
- [ ] Digital timing chart
- [ ] S-parameter curve
- [ ] Power/energy curve

### Basic Features
- [ ] Domain-specific data validation
- [ ] Standard axis/unit configuration
- [ ] Chart composition for electrical/control/signal

### Advance Features
- [ ] Real-time signal visualization
- [ ] Advanced annotation and overlays
- [ ] Export to domain formats (Touchstone, CSV)

---

## Stage 7: App Chart Mechanics/Thermal/Fluid Charts

### Core Features
- [ ] Stress–strain curve
- [ ] Force–displacement curve
- [ ] Displacement/velocity/acceleration curve
- [ ] Modal shape curve
- [ ] Temperature field curve / heatmap
- [ ] Pressure, flow rate curve
- [ ] Concentration/density field heatmap
- [ ] Streamline chart, vector field chart

### Basic Features
- [ ] Domain-specific axis/unit configuration
- [ ] Standard chart templates
- [ ] Data normalization

### Advance Features
- [ ] Real-time simulation charting
- [ ] Multi-field overlay
- [ ] Export to engineering formats (CSV, JSON)

---

## Stage 8: App Chart Biology/Chemical/Cell Charts

### Core Features
- [ ] Cell growth curve
- [ ] Cell activity curve
- [ ] Nutrient consumption curve
- [ ] pH variation curve
- [ ] Dissolved oxygen (DO) curve
- [ ] Reaction rate, conversion rate curve
- [ ] Temperature/stirring/aeration timing curve

### Basic Features
- [ ] Domain-specific chart templates
- [ ] Standard axis/unit configuration
- [ ] Data validation

### Advance Features
- [ ] Real-time biological/chemical charting
- [ ] Multi-parameter overlays
- [ ] Export to bio/chem formats (CSV, JSON)

---

## Stage 9: App Chart Astronomy/Orbit/Quantum Charts

### Core Features
- [ ] 2D orbit trajectory chart
- [ ] 3D orbit trajectory chart
- [ ] Orbit radius/distance–time curve
- [ ] Velocity/acceleration curve
- [ ] Energy curve (kinetic/potential/total)
- [ ] Ephemeris data chart
- [ ] Quantum state probability curve
- [ ] Phase diagram

### Basic Features
- [ ] Domain-specific axis/unit configuration
- [ ] Standard chart templates
- [ ] Data normalization

### Advance Features
- [ ] Real-time astronomy/quantum charting
- [ ] Multi-body overlay
- [ ] Export to astronomy/quantum formats (CSV, JSON)

---

## Stage 10: Cross-Platform & WASM & Output

### Core Features
- [ ] Cross-platform rendering (Rust Widgets)
- [ ] WASM compilation for browser
- [ ] Export PNG/JPG/SVG
- [ ] Export CSV/JSON data

### Basic Features
- [ ] Performance optimization for large datasets (100,000+ points)
- [ ] Real-time refresh, incremental append
- [ ] Multithreaded preprocessing

### Advance Features
- [ ] Automated platform detection and adaptation
- [ ] Export to additional formats (PDF, GLTF)
- [ ] Advanced caching and memory management

---

## Chart Rendering Optimization

### Core Features
- [ ] Efficient drawing primitives (lines, shapes, points)
- [ ] Minimal redraws for static charts
- [ ] Optimized memory usage for chart data

### Basic Features
- [ ] Batch rendering for multiple series
- [ ] Adaptive resolution for large datasets
- [ ] Smart axis/grid rendering (skip unnecessary ticks/labels)
- [ ] GPU acceleration via wgpu integration

### Advance Features
- [ ] Progressive rendering for real-time updates
- [ ] Level-of-detail (LOD) management for zoom/pan
- [ ] Parallel rendering (multi-threaded preprocessing)
- [ ] Dynamic caching for frequently updated charts
- [ ] Asynchronous rendering for WASM/Web
- [ ] Customizable rendering pipeline for user extensions

---

All features are currently marked as incomplete. Update this file as features are implemented.