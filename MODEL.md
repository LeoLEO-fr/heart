# Cardiovascular teaching model

## Interpretation

This simulator illustrates normal circulation using a reduced, directed graph. It does not predict an individual's blood pressure, diagnose disease or model treatment. Vessel diameters, branch lengths and the shapes of the organs are approximate. The simulator combines a [Grab3D heart exterior and fitted cutaway interior](app/assets/README.md) with procedural teaching geometry. The anatomy has not been independently reviewed.

### Circulation

- From the left ventricle, blood travels through the aortic valve into the systemic arteries, loses oxygen in a tissue bed and returns through veins to the right atrium. The coronary sinus is a separate return to the right atrium. The tricuspid valve leads to the right ventricle.
- From the right ventricle, the pulmonary valve opens to the pulmonary trunk. Pulmonary arteries lead to lung beds, which gain oxygen. Pulmonary veins return to the left atrium. The mitral valve completes the route to the left ventricle.
- Systemic arteries and pulmonary veins are shown red. Pulmonary arteries and systemic veins are shown blue. Blue is a convention. Oxygen-poor blood is dark red in life. The interpolated oxygen coordinate is a color fraction, not measured oxygen saturation.
- The directed routes also generate the navigation links. Each heart transit spline maps to the corresponding chamber and valve sequence. Every vessel is reachable from the left ventricle and drains back to it through a complete circulation. Vessel crossings in the picture alone do not form junctions.

### Anatomical scope

The atlas represents a typical adult circulation. It includes coronary, carotid, vertebrobasilar and cerebral vessels, dural sinuses, pulmonary lobes and segmental territories, bronchial and chest wall vessels, the azygos system, digestive and renal vessels, pelvic branches, deep and superficial limb pathways and digital vessels. The glossary uses anatomical terms and descriptive Latin labels for modeled groups. Individual capillaries have no universal proper names. The model samples these networks with enlarged representative channels. Atlas numbers identify examples and subdivisions locally.

- Portal routes cross a digestive or splenic capillary bed, then the hepatic portal vein and liver sinusoids. The model uses a common pattern with the inferior mesenteric vein draining into the splenic vein. It also supplies the liver directly from the hepatic artery. Portal blood remains blue through the second bed. Actual sinusoids mix blood from both sources.
- Renal routes cross glomerular capillaries between the afferent and efferent arterioles, then peritubular capillaries. Only the latter change the tracer colour. Filtration of water and solutes is outside this model.
- The communicating arteries illustrate one possible direction of collateral flow around the circle of Willis. Real direction and magnitude depend on pressure gradients. The model uses fixed routes, a right-dominant coronary pattern and ten illustrative pulmonary territories per side. It simplifies intersegmental venous drainage and common left lung segment fusions.
- The network omits many smaller branches, venous plexuses, alternate anastomoses, individual variations and most microscopic vessels. An atlas segment may represent part of a longer vessel or a group of similar vessels. The graph tests establish continuity, branch coverage and colour transitions. They cannot establish clinical or patient-specific accuracy.

For terminology and background, see [FIPAT Terminologia Anatomica, second edition](https://fipat.library.dal.ca/ta2/) and OpenStax Anatomy and Physiology 2e on [circulatory pathways](https://openstax.org/books/anatomy-and-physiology-2e/pages/20-5-circulatory-pathways) and [kidney anatomy](https://openstax.org/books/anatomy-and-physiology-2e/pages/25-2-gross-anatomy-of-the-kidney).

Low displays the original procedural exterior. Medium and High use the textured Grab3D surface. A smooth blend of atrial and ventricular shortening deforms the surface while the great vessel ends stay fixed. Its surface vessels are illustrations and may overlap the flow graph. Medium and High combine the complete Grab3D exterior with internal tissue extracted from the bundled cutaway. High retains the full 800,000-triangle exterior; the internal derivative has 285,685 triangles. Medium uses reduced surfaces. Source UVs and the cutaway texture maps are retained for internal tissue, with a separate material binding from the exterior. Both layers share the same contraction field and anchor. The internal layer is loaded only for a section or a camera near the heart. The home view keeps the opaque whole exterior. The dedicated section renderer clips the anterior exterior and reveals the fitted tissue; it does not replace the whole heart with the source cutaway. Eight registered approximate landmarks guide selection, annotations and tracer paths. The shader deforms internal valve regions in sync with the simulated openings. This motion is illustrative. Tracers show only gated cardiac transit in the section. The fitted surfaces are open visual geometry, not sealed or independently validated fluid chambers. Registration includes manual scaling and inward projection; source tissue may be distorted. Building chamber volumes, sealing valves and connecting a pressure-driven fluid solver remain separate work. Choose Anatomy for the surrounding vessel network. Low retains schematic chambers with hinged leaflets. Picking uses the camera projection and structure bounds, so overlapping objects may require a label or the menu.

### Vessel appearance

At every realism level, vessel walls follow the same connections as the blood tracers. At a junction the renderer builds triangles between the rims of all connected vessels. These triangles reuse the wall vertices so both sides move together as diameter and pulse change. A bend between two vessels of similar size follows a quadratic curve. The depth pass finds the nearest wall before blending its colour over the cells. This keeps a crossing artery behind a vein from showing through only part of its surface.

[Close-up of the right subclavian and axillary vessels](docs/Shoulder.png)

High rebuilds vessel walls along the existing flow centerlines. Arteries taper along the flow direction and expand slightly with ventricular contraction. Veins widen toward the heart and have an elliptical cross-section. Branch ends flare and the shader adds longitudinal fibers. The shapes and pulse amplitudes are illustrative. They do not change the flow equations, and adjacent branches can still overlap at junctions. The vessel network is procedurally generated.

## Physiology

Let H denote heart rate in beats/min, S stroke volume in mL/beat, and d the global diameter multiplier. At the reference state, H = 72, S = 70, d = 1 and arterial pressure is 120/80 mmHg.

| Quantity | Equation | Reference |
| --- | --- | --- |
| Beat length | 60 / H seconds | 0.833 s |
| Mean cardiac output Q | H × S / 1000 | 5.04 L/min |
| Mean aortic velocity | (1000 Q / 60) / (π (1.18 d)²) | 19.2 cm/s |
| Relative resistance R | 0.85 + 0.15 / d⁴ | 1 |
| Mean pressure M | (reference systolic + 2 × reference diastolic) / 3 × (Q / 5.04) × R | 93.3 mmHg |
| Pulse pressure P | (reference systolic − reference diastolic) × S / 70 | 40 mmHg |
| Systolic / diastolic | M + 2P/3 and M − P/3 | 120 / 80 mmHg |

The inverse fourth-power resistance term is motivated by steady laminar flow. The 15% adjustable resistance fraction is a teaching choice. Pulse pressure scales with stroke volume as a simple fixed-compliance analogy. Mean output is prescribed by the pump. The model has no baroreflex, venous pressure feedback, dynamic afterload, wave propagation or separate pulmonary pressure solution. Extreme slider combinations can yield physiologically implausible readings. The displayed pressures are beat-level estimates. The reference sliders change calibration and the relative pulsatility of flow.

### Cardiac timing and ECG

The phase advances by H / 60 cycles for each simulated second. The atrial contraction follows the P wave, ventricular contraction follows the QRS complex and relaxation follows the T wave. The phase intervals are approximate fractions held fixed across rates. Atrial shortening peaks at phase 0.23. Ventricular shortening starts at 0.23, reaches a plateau around 0.56 and relaxes by 0.80. Its visual amplitude uses an assumed 55 mL residual volume and a damping factor of 0.72. Mesh volumes do not measure stroke volume.

The synthetic trace sums Gaussian waves centered at phases 0.083, 0.208, 0.234, 0.260 and 0.512. P represents atrial depolarization, QRS ventricular depolarization and T ventricular repolarization. It is prefilled at the starting rate, sampled at 250 Hz in simulation time and retained for eight seconds. Each tick samples forward from its starting phase and carries the fractional sample count into the next tick. Changing rate leaves earlier samples intact. There is no electrical field solution, clinical calibration, arrhythmia model or diagnostic interpretation.

### Tracer motion

Each circulating tracer has a persistent position within a sequence of directed line segments. At a junction the unused part of the time step moves it into the next segment. The systemic and pulmonary route sets are paired deterministically, closing every trajectory. The valve gates stop inflow or outflow outside the relevant part of a beat. The time step scales with Q / (5.04 d²). A pulse tied to the outlet opening is modulated by pulse pressure divided by mean pressure. Arteries transmit more of the pulse than veins or capillary beds. Travel uses illustrative speeds by vessel class, with accelerated capillary transit for visibility. The time step is capped at 0.1 seconds of wall time before applying the speed multiplier, so very slow hardware can fall behind real time.

Tracers mark direction and relative motion. Their count and placement do not represent hematocrit, volumetric flux at individual bifurcations or a conservation-law fluid solution. Some crowded tracers are suppressed for legibility. In microscopy the selected vessel is mapped to a straight, enlarged lumen. Biconcave discs rotate and move downstream with a parabolic radial profile, wrapping outside the usual field of view. The CPU computes each cell’s distance and angles in double precision and wraps them before converting to GPU floats. There are no cell collisions or cell-wall mechanics. The relative velocity compares the illustrative local profile with the reference aorta. Cell size and capillary caliber are exaggerated independently.

## Checks and further reading

Automated tests cover endpoint continuity, one exchange bed per path, oxygen states at every join, valid mesh indices, finite attributes, unit conversions, pressure calibration, exclusive valve opening, periodic ECG peaks, pause, and a tracer traversing both loops. The Vulkan test checks position and oxygen agreement to 0.001 in model units. These checks verify program behavior, not medical accuracy. There has been no independent clinical validation or hardware GPU benchmark.

For the underlying concepts, see OpenStax *Anatomy and Physiology 2e* on [cardiac anatomy](https://openstax.org/books/anatomy-and-physiology-2e/pages/19-1-heart-anatomy), [cardiac electrical activity](https://openstax.org/books/anatomy-and-physiology-2e/pages/19-2-cardiac-muscle-and-electrical-activity), [cardiac physiology](https://openstax.org/books/anatomy-and-physiology-2e/pages/19-4-cardiac-physiology), and [blood flow, pressure and resistance](https://openstax.org/books/anatomy-and-physiology-2e/pages/20-2-blood-flow-blood-pressure-and-resistance). The illustrative coefficients and mesh geometry are project choices.
