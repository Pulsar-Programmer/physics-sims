/// A single equation entry
#[derive(Clone)]
pub struct Equation {
    pub formula: &'static str,   // Unicode plaintext — used for search and as fallback
    pub description: &'static str,
    pub vars: &'static str,      // variable legend, shown on expansion
    pub latex: &'static str,     // LaTeX source; pre-rendered to SVG (empty = text fallback)
}

/// A named group of equations within a topic
#[derive(Clone)]
pub struct EqGroup {
    pub name: &'static str,
    pub equations: &'static [Equation],
}

/// A top-level topic (tab)
#[derive(Clone)]
pub struct Topic {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub groups: &'static [EqGroup],
}

// ─── DATA ────────────────────────────────────────────────────────────────────

pub static TOPICS: &[Topic] = &[
    Topic {
        id: "kinematics",
        label: "Kinematics",
        description: "Linear & projectile motion",
        groups: &[
            EqGroup {
                name: "Linear Kinematics",
                equations: &[
                    Equation { formula: "v = v₀ + at", description: "Velocity as a function of time with constant acceleration", vars: "v=final velocity, v₀=initial velocity, a=acceleration, t=time", latex: r#"v = v_0 + at"# },
                    Equation { formula: "x = x₀ + v₀t + ½at²", description: "Position as a function of time with constant acceleration", vars: "x=position, x₀=initial position", latex: r#"x = x_0 + v_0 t + \tfrac{1}{2}at^2"# },
                    Equation { formula: "v² = v₀² + 2a(x − x₀)", description: "Velocity as a function of displacement (time-independent)", vars: "", latex: r#"v^2 = v_0^2 + 2a(x - x_0)"# },
                    Equation { formula: "Δx = ∫v(t) dt", description: "Displacement as the integral of velocity over time", vars: "", latex: r#"\Delta x = \int v(t)\,dt"# },
                    Equation { formula: "a = dv/dt = d²x/dt²", description: "Acceleration as first derivative of velocity or second of position", vars: "", latex: r#"a = \dfrac{dv}{dt} = \dfrac{d^2x}{dt^2}"# },
                    Equation { formula: "v̄ = Δx/Δt", description: "Average velocity over a time interval", vars: "", latex: r#"\bar{v} = \dfrac{\Delta x}{\Delta t}"# },
                    Equation { formula: "x_cm = Σmᵢxᵢ / Σmᵢ", description: "Position of the center of mass of a system", vars: "mᵢ=mass of each particle", latex: r#"x_{cm} = \dfrac{\sum m_i x_i}{\sum m_i}"# },
                    Equation { formula: "v_cm = Σmᵢvᵢ / Σmᵢ", description: "Velocity of the center of mass", vars: "", latex: r#"v_{cm} = \dfrac{\sum m_i v_i}{\sum m_i}"# },
                ],
            },
            EqGroup {
                name: "Projectile Motion",
                equations: &[
                    Equation { formula: "x(t) = x₀ + v₀cosθ · t", description: "Horizontal position (no air resistance)", vars: "θ=launch angle", latex: r#"x(t) = x_0 + v_0\cos\theta\cdot t"# },
                    Equation { formula: "y(t) = y₀ + v₀sinθ · t − ½gt²", description: "Vertical position under gravity", vars: "g=9.8 m/s²", latex: r#"y(t) = y_0 + v_0\sin\theta\cdot t - \tfrac{1}{2}gt^2"# },
                    Equation { formula: "vₓ = v₀cosθ", description: "Horizontal velocity component (constant)", vars: "", latex: r#"v_x = v_0\cos\theta"# },
                    Equation { formula: "vᵧ = v₀sinθ − gt", description: "Vertical velocity component", vars: "", latex: r#"v_y = v_0\sin\theta - gt"# },
                    Equation { formula: "R = v₀²sin(2θ)/g", description: "Horizontal range on flat ground", vars: "R=range", latex: r#"R = \dfrac{v_0^2\sin(2\theta)}{g}"# },
                ],
            },
        ],
    },
    Topic {
        id: "force",
        label: "Force & Dynamics",
        description: "Newton's laws, friction, springs",
        groups: &[
            EqGroup {
                name: "Newton's Laws",
                equations: &[
                    Equation { formula: "F_net = ma", description: "Net force equals mass times acceleration (Newton's 2nd law)", vars: "F=force (N), m=mass (kg), a=acceleration (m/s²)", latex: r#"F_{net} = ma"# },
                    Equation { formula: "F₁₂ = −F₂₁", description: "Newton's 3rd law: equal and opposite forces", vars: "", latex: r#"F_{12} = -F_{21}"# },
                    Equation { formula: "p = mv", description: "Linear momentum", vars: "p=momentum (kg·m/s)", latex: r#"p = mv"# },
                    Equation { formula: "F_net = dp/dt", description: "Net force as rate of change of momentum", vars: "", latex: r#"F_{net} = \dfrac{dp}{dt}"# },
                    Equation { formula: "J = ΔP = ∫F dt", description: "Impulse equals change in momentum", vars: "J=impulse (N·s)", latex: r#"J = \Delta p = \int F\,dt"# },
                ],
            },
            EqGroup {
                name: "Friction & Normal Force",
                equations: &[
                    Equation { formula: "f_s ≤ μ_s N", description: "Static friction force (maximum value)", vars: "μ_s=static friction coeff, N=normal force", latex: r#"f_s \le \mu_s N"# },
                    Equation { formula: "f_k = μ_k N", description: "Kinetic friction force", vars: "μ_k=kinetic friction coeff", latex: r#"f_k = \mu_k N"# },
                    Equation { formula: "N = mg cosθ", description: "Normal force on an inclined plane", vars: "θ=angle of incline", latex: r#"N = mg\cos\theta"# },
                ],
            },
            EqGroup {
                name: "Springs (Hooke's Law)",
                equations: &[
                    Equation { formula: "F_spring = −kx", description: "Spring restoring force (Hooke's law)", vars: "k=spring constant (N/m), x=displacement from equilibrium", latex: r#"F_{spring} = -kx"# },
                    Equation { formula: "U_spring = ½kx²", description: "Elastic potential energy stored in a spring", vars: "U=potential energy (J)", latex: r#"U_{spring} = \tfrac{1}{2}kx^2"# },
                ],
            },
        ],
    },
    Topic {
        id: "energy",
        label: "Work & Energy",
        description: "Work, kinetic/potential energy, power",
        groups: &[
            EqGroup {
                name: "Work & Kinetic Energy",
                equations: &[
                    Equation { formula: "W = ∫F · ds = Fd cosθ", description: "Work done by a force (constant or integrated)", vars: "W=work (J), θ=angle between F and displacement", latex: r#"W = \int \vec{F}\cdot d\vec{s} = Fd\cos\theta"# },
                    Equation { formula: "W_net = ΔKE", description: "Work-energy theorem", vars: "", latex: r#"W_{net} = \Delta KE"# },
                    Equation { formula: "KE = ½mv²", description: "Kinetic energy of a moving object", vars: "KE=kinetic energy (J)", latex: r#"KE = \tfrac{1}{2}mv^2"# },
                ],
            },
            EqGroup {
                name: "Potential Energy",
                equations: &[
                    Equation { formula: "U_grav = mgh", description: "Gravitational potential energy near Earth's surface", vars: "h=height above reference", latex: r#"U_{grav} = mgh"# },
                    Equation { formula: "F = −dU/dx", description: "Force as the negative gradient of potential energy", vars: "", latex: r#"F = -\dfrac{dU}{dx}"# },
                    Equation { formula: "E_mech = KE + U = const", description: "Conservation of mechanical energy (no friction)", vars: "", latex: r#"E_{mech} = KE + U = \text{const}"# },
                ],
            },
            EqGroup {
                name: "Power",
                equations: &[
                    Equation { formula: "P = dW/dt = F · v", description: "Power as rate of work or force dot velocity", vars: "P=power (W)", latex: r#"P = \dfrac{dW}{dt} = \vec{F}\cdot\vec{v}"# },
                    Equation { formula: "P_avg = W/Δt", description: "Average power over a time interval", vars: "", latex: r#"P_{avg} = \dfrac{W}{\Delta t}"# },
                ],
            },
        ],
    },
    Topic {
        id: "momentum",
        label: "Momentum",
        description: "Collisions, center of mass",
        groups: &[
            EqGroup {
                name: "Conservation of Momentum",
                equations: &[
                    Equation { formula: "Σp_before = Σp_after", description: "Total momentum conserved when no external force", vars: "", latex: r#"\sum p_{before} = \sum p_{after}"# },
                    Equation { formula: "m₁v₁ + m₂v₂ = m₁v₁' + m₂v₂'", description: "Momentum conservation for two-body collision", vars: "primes denote post-collision velocities", latex: r#"m_1 v_1 + m_2 v_2 = m_1 v_1' + m_2 v_2'"# },
                ],
            },
            EqGroup {
                name: "Elastic & Inelastic Collisions",
                equations: &[
                    Equation { formula: "½m₁v₁² + ½m₂v₂² = ½m₁v₁'² + ½m₂v₂'²", description: "KE conserved only in elastic collisions", vars: "", latex: r#"\tfrac{1}{2}m_1 v_1^2 + \tfrac{1}{2}m_2 v_2^2 = \tfrac{1}{2}m_1 v_1'^2 + \tfrac{1}{2}m_2 v_2'^2"# },
                    Equation { formula: "v₁' = ((m₁−m₂)v₁ + 2m₂v₂)/(m₁+m₂)", description: "Post-collision velocity of object 1 (elastic)", vars: "", latex: r#"v_1' = \dfrac{(m_1 - m_2)v_1 + 2m_2 v_2}{m_1 + m_2}"# },
                    Equation { formula: "v_f = (m₁v₁ + m₂v₂)/(m₁+m₂)", description: "Final velocity in perfectly inelastic collision", vars: "", latex: r#"v_f = \dfrac{m_1 v_1 + m_2 v_2}{m_1 + m_2}"# },
                ],
            },
        ],
    },
    Topic {
        id: "rotation",
        label: "Rotation",
        description: "Torque, angular motion, moment of inertia",
        groups: &[
            EqGroup {
                name: "Angular Kinematics",
                equations: &[
                    Equation { formula: "ω = dθ/dt", description: "Angular velocity as derivative of angle", vars: "ω=angular velocity (rad/s), θ=angle (rad)", latex: r#"\omega = \dfrac{d\theta}{dt}"# },
                    Equation { formula: "α = dω/dt", description: "Angular acceleration as derivative of angular velocity", vars: "α=angular acceleration (rad/s²)", latex: r#"\alpha = \dfrac{d\omega}{dt}"# },
                    Equation { formula: "ω = ω₀ + αt", description: "Angular velocity with constant angular acceleration", vars: "", latex: r#"\omega = \omega_0 + \alpha t"# },
                    Equation { formula: "θ = θ₀ + ω₀t + ½αt²", description: "Angular position with constant angular acceleration", vars: "", latex: r#"\theta = \theta_0 + \omega_0 t + \tfrac{1}{2}\alpha t^2"# },
                    Equation { formula: "v = rω", description: "Tangential velocity from angular velocity", vars: "r=radius", latex: r#"v = r\omega"# },
                    Equation { formula: "a_t = rα", description: "Tangential acceleration", vars: "", latex: r#"a_t = r\alpha"# },
                    Equation { formula: "a_c = v²/r = ω²r", description: "Centripetal acceleration toward axis", vars: "", latex: r#"a_c = \dfrac{v^2}{r} = \omega^2 r"# },
                ],
            },
            EqGroup {
                name: "Torque & Moment of Inertia",
                equations: &[
                    Equation { formula: "τ = r × F = rF sinθ", description: "Torque as cross product of radius and force", vars: "τ=torque (N·m)", latex: r#"\tau = \vec{r}\times\vec{F} = rF\sin\theta"# },
                    Equation { formula: "τ_net = Iα", description: "Rotational analog of Newton's 2nd law", vars: "I=moment of inertia (kg·m²)", latex: r#"\tau_{net} = I\alpha"# },
                    Equation { formula: "I = Σmᵢrᵢ²", description: "Moment of inertia (discrete masses)", vars: "", latex: r#"I = \sum m_i r_i^2"# },
                    Equation { formula: "I = ∫r² dm", description: "Moment of inertia (continuous body)", vars: "", latex: r#"I = \int r^2\,dm"# },
                    Equation { formula: "I_parallel = I_cm + Md²", description: "Parallel axis theorem", vars: "d=distance from CM to new axis", latex: r#"I_{parallel} = I_{cm} + Md^2"# },
                ],
            },
            EqGroup {
                name: "Common Moments of Inertia",
                equations: &[
                    Equation { formula: "I_rod_cm = (1/12)ML²", description: "Thin rod about center", vars: "L=length", latex: r#"I_{rod,cm} = \tfrac{1}{12}ML^2"# },
                    Equation { formula: "I_rod_end = (1/3)ML²", description: "Thin rod about one end", vars: "", latex: r#"I_{rod,end} = \tfrac{1}{3}ML^2"# },
                    Equation { formula: "I_disk = ½MR²", description: "Solid disk or cylinder about center axis", vars: "R=radius", latex: r#"I_{disk} = \tfrac{1}{2}MR^2"# },
                    Equation { formula: "I_sphere = (2/5)MR²", description: "Solid sphere about diameter", vars: "", latex: r#"I_{sphere} = \tfrac{2}{5}MR^2"# },
                    Equation { formula: "I_hoop = MR²", description: "Thin hoop about center axis", vars: "", latex: r#"I_{hoop} = MR^2"# },
                ],
            },
            EqGroup {
                name: "Angular Momentum",
                equations: &[
                    Equation { formula: "L = Iω", description: "Angular momentum of a rigid body", vars: "L=angular momentum (kg·m²/s)", latex: r#"L = I\omega"# },
                    Equation { formula: "L = r × p", description: "Angular momentum of a point mass", vars: "", latex: r#"\vec{L} = \vec{r}\times\vec{p}"# },
                    Equation { formula: "τ_net = dL/dt", description: "Net torque as rate of change of angular momentum", vars: "", latex: r#"\tau_{net} = \dfrac{dL}{dt}"# },
                    Equation { formula: "ΣL = const (no external torque)", description: "Conservation of angular momentum", vars: "", latex: r#"\sum L = \text{const}\quad(\text{no external torque})"# },
                    Equation { formula: "KE_rot = ½Iω²", description: "Rotational kinetic energy", vars: "", latex: r#"KE_{rot} = \tfrac{1}{2}I\omega^2"# },
                ],
            },
        ],
    },
    Topic {
        id: "oscillations",
        label: "Oscillations",
        description: "SHM, springs, pendulums",
        groups: &[
            EqGroup {
                name: "Simple Harmonic Motion",
                equations: &[
                    Equation { formula: "x(t) = A cos(ωt + φ)", description: "Position in SHM as function of time", vars: "A=amplitude, φ=phase constant", latex: r#"x(t) = A\cos(\omega t + \varphi)"# },
                    Equation { formula: "v(t) = −Aω sin(ωt + φ)", description: "Velocity in SHM", vars: "", latex: r#"v(t) = -A\omega\sin(\omega t + \varphi)"# },
                    Equation { formula: "a(t) = −Aω² cos(ωt + φ)", description: "Acceleration in SHM", vars: "", latex: r#"a(t) = -A\omega^2\cos(\omega t + \varphi)"# },
                    Equation { formula: "a = −ω²x", description: "Defining condition for SHM: acceleration proportional to −x", vars: "", latex: r#"a = -\omega^2 x"# },
                    Equation { formula: "T = 2π/ω = 1/f", description: "Period and frequency relationship", vars: "T=period (s), f=frequency (Hz)", latex: r#"T = \dfrac{2\pi}{\omega} = \dfrac{1}{f}"# },
                ],
            },
            EqGroup {
                name: "Spring-Mass System",
                equations: &[
                    Equation { formula: "ω = √(k/m)", description: "Angular frequency of spring-mass SHM", vars: "", latex: r#"\omega = \sqrt{\dfrac{k}{m}}"# },
                    Equation { formula: "T = 2π√(m/k)", description: "Period of spring-mass system", vars: "", latex: r#"T = 2\pi\sqrt{\dfrac{m}{k}}"# },
                    Equation { formula: "E = ½kA²", description: "Total mechanical energy in spring SHM", vars: "", latex: r#"E = \tfrac{1}{2}kA^2"# },
                ],
            },
            EqGroup {
                name: "Simple Pendulum",
                equations: &[
                    Equation { formula: "ω ≈ √(g/L)", description: "Angular frequency of simple pendulum (small angles)", vars: "L=length", latex: r#"\omega \approx \sqrt{\dfrac{g}{L}}"# },
                    Equation { formula: "T ≈ 2π√(L/g)", description: "Period of simple pendulum (small angles)", vars: "", latex: r#"T \approx 2\pi\sqrt{\dfrac{L}{g}}"# },
                ],
            },
        ],
    },
    Topic {
        id: "gravity",
        label: "Gravity",
        description: "Universal gravitation, orbits, Kepler",
        groups: &[
            EqGroup {
                name: "Newton's Law of Gravitation",
                equations: &[
                    Equation { formula: "F_g = Gm₁m₂/r²", description: "Gravitational force between two point masses", vars: "G=6.674×10⁻¹¹ N·m²/kg²", latex: r#"F_g = \dfrac{Gm_1 m_2}{r^2}"# },
                    Equation { formula: "g = GM/r²", description: "Gravitational field strength at distance r from mass M", vars: "", latex: r#"g = \dfrac{GM}{r^2}"# },
                    Equation { formula: "U_grav = −Gm₁m₂/r", description: "Gravitational potential energy (zero at infinity)", vars: "", latex: r#"U_{grav} = -\dfrac{Gm_1 m_2}{r}"# },
                ],
            },
            EqGroup {
                name: "Orbital Mechanics",
                equations: &[
                    Equation { formula: "v_orbit = √(GM/r)", description: "Circular orbital speed", vars: "r=orbital radius", latex: r#"v_{orbit} = \sqrt{\dfrac{GM}{r}}"# },
                    Equation { formula: "v_escape = √(2GM/r)", description: "Escape velocity from surface", vars: "", latex: r#"v_{escape} = \sqrt{\dfrac{2GM}{r}}"# },
                    Equation { formula: "T² = (4π²/GM) r³", description: "Kepler's 3rd law: T² proportional to r³", vars: "", latex: r#"T^2 = \dfrac{4\pi^2}{GM}r^3"# },
                ],
            },
        ],
    },
    Topic {
        id: "em_fields",
        label: "E&M Fields",
        description: "Coulomb, Gauss, electric potential",
        groups: &[
            EqGroup {
                name: "Coulomb's Law & Electric Field",
                equations: &[
                    Equation { formula: "F = kq₁q₂/r²", description: "Coulomb's law: force between point charges", vars: "k=8.99×10⁹ N·m²/C²", latex: r#"F = \dfrac{kq_1 q_2}{r^2}"# },
                    Equation { formula: "E = kq/r²", description: "Electric field magnitude from a point charge", vars: "E=electric field (N/C)", latex: r#"E = \dfrac{kq}{r^2}"# },
                    Equation { formula: "E = F/q₀", description: "Definition of electric field via test charge", vars: "q₀=test charge", latex: r#"E = \dfrac{F}{q_0}"# },
                    Equation { formula: "E_net = ΣEᵢ (superposition)", description: "Electric fields add by superposition", vars: "", latex: r#"\vec{E}_{net} = \sum \vec{E}_i"# },
                ],
            },
            EqGroup {
                name: "Gauss's Law",
                equations: &[
                    Equation { formula: "ΦE = ∮E · dA = Q_enc/ε₀", description: "Gauss's law: electric flux through closed surface", vars: "ε₀=8.85×10⁻¹² C²/(N·m²), Q_enc=enclosed charge", latex: r#"\Phi_E = \oint \vec{E}\cdot d\vec{A} = \dfrac{Q_{enc}}{\varepsilon_0}"# },
                    Equation { formula: "E = σ/ε₀ (infinite plane)", description: "Field from infinite sheet of charge density σ", vars: "σ=surface charge density", latex: r#"E = \dfrac{\sigma}{\varepsilon_0}"# },
                    Equation { formula: "E = λ/(2πε₀r) (line charge)", description: "Field from infinite line charge", vars: "λ=linear charge density", latex: r#"E = \dfrac{\lambda}{2\pi\varepsilon_0 r}"# },
                    Equation { formula: "E = Q/(4πε₀r²) (outside sphere)", description: "Field outside a uniformly charged sphere", vars: "", latex: r#"E = \dfrac{Q}{4\pi\varepsilon_0 r^2}"# },
                    Equation { formula: "E = 0 (inside conductor)", description: "Electric field is zero inside a conductor in equilibrium", vars: "", latex: r#"E = 0"# },
                ],
            },
            EqGroup {
                name: "Electric Potential",
                equations: &[
                    Equation { formula: "V = kq/r", description: "Electric potential from a point charge", vars: "V=electric potential (V)", latex: r#"V = \dfrac{kq}{r}"# },
                    Equation { formula: "V = W/q = U/q", description: "Potential as work per unit charge", vars: "", latex: r#"V = \dfrac{W}{q} = \dfrac{U}{q}"# },
                    Equation { formula: "ΔV = −∫E · dl", description: "Potential difference as line integral of E", vars: "", latex: r#"\Delta V = -\int \vec{E}\cdot d\vec{l}"# },
                    Equation { formula: "E = −dV/dx", description: "Electric field as negative gradient of potential (1D)", vars: "", latex: r#"E = -\dfrac{dV}{dx}"# },
                    Equation { formula: "U = qV = kq₁q₂/r", description: "Electric potential energy of a charge in a field", vars: "", latex: r#"U = qV = \dfrac{kq_1 q_2}{r}"# },
                ],
            },
            EqGroup {
                name: "Capacitors",
                equations: &[
                    Equation { formula: "C = Q/V", description: "Definition of capacitance", vars: "C=capacitance (F)", latex: r#"C = \dfrac{Q}{V}"# },
                    Equation { formula: "C_parallel = ε₀A/d", description: "Capacitance of a parallel-plate capacitor", vars: "A=plate area, d=separation", latex: r#"C_{parallel} = \dfrac{\varepsilon_0 A}{d}"# },
                    Equation { formula: "U_C = ½CV² = Q²/(2C)", description: "Energy stored in a capacitor", vars: "", latex: r#"U_C = \tfrac{1}{2}CV^2 = \dfrac{Q^2}{2C}"# },
                    Equation { formula: "C_series: 1/C = Σ(1/Cᵢ)", description: "Capacitors in series", vars: "", latex: r#"\dfrac{1}{C_{series}} = \sum \dfrac{1}{C_i}"# },
                    Equation { formula: "C_parallel: C = ΣCᵢ", description: "Capacitors in parallel", vars: "", latex: r#"C_{parallel} = \sum C_i"# },
                ],
            },
        ],
    },
    Topic {
        id: "circuits",
        label: "Circuits",
        description: "Ohm's law, Kirchhoff, RC, RL",
        groups: &[
            EqGroup {
                name: "Ohm's Law & Resistance",
                equations: &[
                    Equation { formula: "V = IR", description: "Ohm's law", vars: "V=voltage (V), I=current (A), R=resistance (Ω)", latex: r#"V = IR"# },
                    Equation { formula: "R = ρL/A", description: "Resistance from resistivity, length, and cross-section", vars: "ρ=resistivity (Ω·m), L=length, A=area", latex: r#"R = \dfrac{\rho L}{A}"# },
                    Equation { formula: "P = IV = I²R = V²/R", description: "Power dissipated in a resistor", vars: "P=power (W)", latex: r#"P = IV = I^2 R = \dfrac{V^2}{R}"# },
                    Equation { formula: "R_series = ΣRᵢ", description: "Resistors in series", vars: "", latex: r#"R_{series} = \sum R_i"# },
                    Equation { formula: "1/R_parallel = Σ(1/Rᵢ)", description: "Resistors in parallel", vars: "", latex: r#"\dfrac{1}{R_{parallel}} = \sum \dfrac{1}{R_i}"# },
                ],
            },
            EqGroup {
                name: "Kirchhoff's Laws",
                equations: &[
                    Equation { formula: "ΣI_in = ΣI_out (KCL)", description: "Kirchhoff's Current Law: current conserved at a node", vars: "", latex: r#"\sum I_{in} = \sum I_{out}"# },
                    Equation { formula: "ΣV_loop = 0 (KVL)", description: "Kirchhoff's Voltage Law: voltage sum around any loop is zero", vars: "", latex: r#"\sum V_{loop} = 0"# },
                ],
            },
            EqGroup {
                name: "RC Circuits",
                equations: &[
                    Equation { formula: "τ = RC", description: "Time constant of an RC circuit", vars: "τ=time constant (s)", latex: r#"\tau = RC"# },
                    Equation { formula: "Q(t) = Cε(1 − e^(−t/τ))", description: "Charge buildup on capacitor during charging", vars: "ε=EMF source voltage", latex: r#"Q(t) = C\varepsilon\left(1 - e^{-t/\tau}\right)"# },
                    Equation { formula: "I(t) = (ε/R) e^(−t/τ)", description: "Current during RC charging", vars: "", latex: r#"I(t) = \dfrac{\varepsilon}{R}e^{-t/\tau}"# },
                    Equation { formula: "Q(t) = Q₀ e^(−t/τ)", description: "Charge decay during RC discharging", vars: "", latex: r#"Q(t) = Q_0 e^{-t/\tau}"# },
                ],
            },
            EqGroup {
                name: "RL Circuits",
                equations: &[
                    Equation { formula: "τ = L/R", description: "Time constant of an RL circuit", vars: "L=inductance (H)", latex: r#"\tau = \dfrac{L}{R}"# },
                    Equation { formula: "I(t) = (ε/R)(1 − e^(−t/τ))", description: "Current buildup in RL circuit from zero", vars: "", latex: r#"I(t) = \dfrac{\varepsilon}{R}\left(1 - e^{-t/\tau}\right)"# },
                    Equation { formula: "I(t) = I₀ e^(−Rt/L)", description: "Current decay in RL circuit (source removed)", vars: "", latex: r#"I(t) = I_0 e^{-Rt/L}"# },
                ],
            },
            EqGroup {
                name: "LC Oscillations",
                equations: &[
                    Equation { formula: "ω₀ = 1/√(LC)", description: "Natural angular frequency of LC oscillator", vars: "", latex: r#"\omega_0 = \dfrac{1}{\sqrt{LC}}"# },
                    Equation { formula: "T = 2π√(LC)", description: "Period of LC oscillations", vars: "", latex: r#"T = 2\pi\sqrt{LC}"# },
                    Equation { formula: "Q(t) = Q_max cos(ω₀t + φ)", description: "Charge oscillation in an ideal LC circuit", vars: "", latex: r#"Q(t) = Q_{max}\cos(\omega_0 t + \varphi)"# },
                    Equation { formula: "U_total = ½LI² + Q²/(2C) = const", description: "Total energy conserved in LC circuit", vars: "", latex: r#"U_{total} = \tfrac{1}{2}LI^2 + \dfrac{Q^2}{2C} = \text{const}"# },
                ],
            },
        ],
    },
    Topic {
        id: "magnetism",
        label: "Magnetism",
        description: "Magnetic forces, Biot-Savart, Ampere",
        groups: &[
            EqGroup {
                name: "Magnetic Force",
                equations: &[
                    Equation { formula: "F = qv × B", description: "Lorentz force on a moving charge", vars: "B=magnetic field (T)", latex: r#"\vec{F} = q\vec{v}\times\vec{B}"# },
                    Equation { formula: "F = IL × B", description: "Force on a current-carrying wire in a field", vars: "L=length vector along current", latex: r#"\vec{F} = I\vec{L}\times\vec{B}"# },
                    Equation { formula: "r = mv/(|q|B)", description: "Radius of circular motion of a charge in B field", vars: "", latex: r#"r = \dfrac{mv}{|q|B}"# },
                    Equation { formula: "τ = μ × B = NIAB sinθ", description: "Torque on a magnetic dipole / current loop", vars: "μ=magnetic moment, N=turns, A=area", latex: r#"\tau = \vec{\mu}\times\vec{B} = NIAB\sin\theta"# },
                ],
            },
            EqGroup {
                name: "Biot-Savart Law",
                equations: &[
                    Equation { formula: "dB = (μ₀/4π)(I dl × r̂)/r²", description: "Biot-Savart law: differential B from current element", vars: "μ₀=4π×10⁻⁷ T·m/A", latex: r#"d\vec{B} = \dfrac{\mu_0}{4\pi}\dfrac{I\,d\vec{l}\times\hat{r}}{r^2}"# },
                    Equation { formula: "B = μ₀I/(2πr)  (infinite wire)", description: "Magnetic field from a long straight wire", vars: "", latex: r#"B = \dfrac{\mu_0 I}{2\pi r}"# },
                    Equation { formula: "B = μ₀I/(2R)  (center of loop)", description: "Magnetic field at center of a circular current loop", vars: "R=loop radius", latex: r#"B = \dfrac{\mu_0 I}{2R}"# },
                ],
            },
            EqGroup {
                name: "Ampere's Law",
                equations: &[
                    Equation { formula: "∮B · dl = μ₀I_enc", description: "Ampere's law in integral form", vars: "I_enc=current enclosed by Amperian loop", latex: r#"\oint \vec{B}\cdot d\vec{l} = \mu_0 I_{enc}"# },
                    Equation { formula: "B = μ₀nI  (solenoid)", description: "Field inside an ideal solenoid", vars: "n=turns per unit length", latex: r#"B = \mu_0 n I"# },
                    Equation { formula: "B = μ₀NI/(2πr)  (toroid)", description: "Field inside a toroid", vars: "N=total turns", latex: r#"B = \dfrac{\mu_0 N I}{2\pi r}"# },
                ],
            },
        ],
    },
    Topic {
        id: "induction",
        label: "Induction",
        description: "Faraday, Lenz, inductance",
        groups: &[
            EqGroup {
                name: "Faraday's Law",
                equations: &[
                    Equation { formula: "ε = −dΦ_B/dt", description: "Faraday's law: induced EMF from changing magnetic flux", vars: "ε=induced EMF (V), Φ_B=magnetic flux (Wb)", latex: r#"\varepsilon = -\dfrac{d\Phi_B}{dt}"# },
                    Equation { formula: "ΦB = ∫B · dA = BA cosθ", description: "Magnetic flux through a surface", vars: "", latex: r#"\Phi_B = \int \vec{B}\cdot d\vec{A} = BA\cos\theta"# },
                    Equation { formula: "ε = −N dΦ_B/dt", description: "Faraday's law for a coil of N turns", vars: "N=number of turns", latex: r#"\varepsilon = -N\dfrac{d\Phi_B}{dt}"# },
                ],
            },
            EqGroup {
                name: "Lenz's Law & Motional EMF",
                equations: &[
                    Equation { formula: "ε_motional = (v × B) · L", description: "EMF induced by a conductor moving through B field", vars: "v=velocity, L=length of conductor", latex: r#"\varepsilon_{motional} = (\vec{v}\times\vec{B})\cdot\vec{L}"# },
                    Equation { formula: "ε = BLv", description: "Motional EMF for straight conductor perpendicular to B", vars: "", latex: r#"\varepsilon = BLv"# },
                ],
            },
            EqGroup {
                name: "Self-Inductance",
                equations: &[
                    Equation { formula: "ε_L = −L dI/dt", description: "Self-induced EMF in an inductor", vars: "L=self-inductance (H)", latex: r#"\varepsilon_L = -L\dfrac{dI}{dt}"# },
                    Equation { formula: "L = NΦ_B/I", description: "Inductance defined by flux linkage", vars: "", latex: r#"L = \dfrac{N\Phi_B}{I}"# },
                    Equation { formula: "L_solenoid = μ₀n²V", description: "Inductance of a solenoid", vars: "n=turns/length, V=volume", latex: r#"L_{solenoid} = \mu_0 n^2 V"# },
                    Equation { formula: "U_L = ½LI²", description: "Energy stored in inductor's magnetic field", vars: "", latex: r#"U_L = \tfrac{1}{2}LI^2"# },
                ],
            },
        ],
    },
];
