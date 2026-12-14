# Cardiovascular teaching model

## Interpretation

This simulator illustrates normal circulation using a reduced, directed graph. It does not predict an individual's blood pressure, diagnose disease or model treatment. Vessel diameters, branch lengths and the shapes of the organs are approximate. The simulator combines a [Grab3D heart exterior](app/assets/README.md) with procedural teaching geometry. The anatomy has not been independently reviewed.

### Circulation

- From the left ventricle, blood travels through the aortic valve into the systemic arteries, loses oxygen in a tissue bed and returns through veins to the right atrium. The coronary sinus is a separate return to the right atrium. The tricuspid valve leads to the right ventricle.
- From the right ventricle, the pulmonary valve opens to the pulmonary trunk. Pulmonary arteries lead to lung beds, which gain oxygen. Pulmonary veins return to the left atrium. The mitral valve completes the route to the left ventricle.
- Systemic arteries and pulmonary veins are shown red. Pulmonary arteries and systemic veins are shown blue. Blue is a convention. Oxygen-poor blood is dark red in life. The interpolated oxygen coordinate is a color fraction, not measured oxygen saturation.
- The model includes head, arms, renal, trunk, coronary and lower limb branches. Peripheral beds are representative and enlarged. Many real vessels, organs, shunts, anatomical variants and microvascular connections are omitted. Branches may intersect geometrically. A crossing connects only where the directed paths share an endpoint.

Low displays the original procedural exterior. Medium and High use the textured Grab3D surface. A smooth blend of atrial and ventricular shortening deforms the surface while the great vessel ends stay fixed. Its surface vessels are illustrations and may overlap the flow graph. In Heart section, Medium and High reuse the anatomy view’s exterior. A section-specific scale and offset fit it around the four schematic chambers. The shader cuts an anterior opening in anatomical coordinates and shades exposed back faces as muscle. Low retains the procedural shell. The chamber linings, wall thickness and valves are illustrative at every level. The exterior and interior can intersect during contraction or at oblique viewing angles. Valves move as hinged surfaces. Support cords and wall deformation are illustrative. The cutaway suppresses finer branches and clips overlying vessels. Picking uses the camera projection and structure bounds, so overlapping objects may require a label or the menu.

### Vessel appearance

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
