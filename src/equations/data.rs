/// A single equation entry
#[derive(Clone)]
pub struct Equation {
    pub formula: &'static str,   // LaTeX-style string (displayed as-is in egui)
    pub description: &'static str,
    pub vars: &'static str,      // variable legend, shown on expansion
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
                    Equation { formula: "v = v₀ + at", description: "Velocity as a function of time with constant acceleration", vars: "v=final velocity, v₀=initial velocity, a=acceleration, t=time" },
                    Equation { formula: "x = x₀ + v₀t + ½at²", description: "Position as a function of time with constant acceleration", vars: "x=position, x₀=initial position" },
                    Equation { formula: "v² = v₀² + 2a(x − x₀)", description: "Velocity as a function of displacement (time-independent)", vars: "" },
                    Equation { formula: "Δx = ∫v(t) dt", description: "Displacement as the integral of velocity over time", vars: "" },
                    Equation { formula: "a = dv/dt = d²x/dt²", description: "Acceleration as first derivative of velocity or second of position", vars: "" },
                    Equation { formula: "v̄ = Δx/Δt", description: "Average velocity over a time interval", vars: "" },
                    Equation { formula: "x_cm = Σmᵢxᵢ / Σmᵢ", description: "Position of the center of mass of a system", vars: "mᵢ=mass of each particle" },
                    Equation { formula: "v_cm = Σmᵢvᵢ / Σmᵢ", description: "Velocity of the center of mass", vars: "" },
                ],
            },
            EqGroup {
                name: "Projectile Motion",
                equations: &[
                    Equation { formula: "x(t) = x₀ + v₀cosθ · t", description: "Horizontal position (no air resistance)", vars: "θ=launch angle" },
                    Equation { formula: "y(t) = y₀ + v₀sinθ · t − ½gt²", description: "Vertical position under gravity", vars: "g=9.8 m/s²" },
                    Equation { formula: "vₓ = v₀cosθ", description: "Horizontal velocity component (constant)", vars: "" },
                    Equation { formula: "vᵧ = v₀sinθ − gt", description: "Vertical velocity component", vars: "" },
                    Equation { formula: "R = v₀²sin(2θ)/g", description: "Horizontal range on flat ground", vars: "R=range" },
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
                    Equation { formula: "F_net = ma", description: "Net force equals mass times acceleration (Newton's 2nd law)", vars: "F=force (N), m=mass (kg), a=acceleration (m/s²)" },
                    Equation { formula: "F₁₂ = −F₂₁", description: "Newton's 3rd law: equal and opposite forces", vars: "" },
                    Equation { formula: "p = mv", description: "Linear momentum", vars: "p=momentum (kg·m/s)" },
                    Equation { formula: "F_net = dp/dt", description: "Net force as rate of change of momentum", vars: "" },
                    Equation { formula: "J = ΔP = ∫F dt", description: "Impulse equals change in momentum", vars: "J=impulse (N·s)" },
                ],
            },
            EqGroup {
                name: "Friction & Normal Force",
                equations: &[
                    Equation { formula: "f_s ≤ μ_s N", description: "Static friction force (maximum value)", vars: "μ_s=static friction coeff, N=normal force" },
                    Equation { formula: "f_k = μ_k N", description: "Kinetic friction force", vars: "μ_k=kinetic friction coeff" },
                    Equation { formula: "N = mg cosθ", description: "Normal force on an inclined plane", vars: "θ=angle of incline" },
                ],
            },
            EqGroup {
                name: "Springs (Hooke's Law)",
                equations: &[
                    Equation { formula: "F_spring = −kx", description: "Spring restoring force (Hooke's law)", vars: "k=spring constant (N/m), x=displacement from equilibrium" },
                    Equation { formula: "U_spring = ½kx²", description: "Elastic potential energy stored in a spring", vars: "U=potential energy (J)" },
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
                    Equation { formula: "W = ∫F · ds = Fd cosθ", description: "Work done by a force (constant or integrated)", vars: "W=work (J), θ=angle between F and displacement" },
                    Equation { formula: "W_net = ΔKE", description: "Work-energy theorem", vars: "" },
                    Equation { formula: "KE = ½mv²", description: "Kinetic energy of a moving object", vars: "KE=kinetic energy (J)" },
                ],
            },
            EqGroup {
                name: "Potential Energy",
                equations: &[
                    Equation { formula: "U_grav = mgh", description: "Gravitational potential energy near Earth's surface", vars: "h=height above reference" },
                    Equation { formula: "F = −dU/dx", description: "Force as the negative gradient of potential energy", vars: "" },
                    Equation { formula: "E_mech = KE + U = const", description: "Conservation of mechanical energy (no friction)", vars: "" },
                ],
            },
            EqGroup {
                name: "Power",
                equations: &[
                    Equation { formula: "P = dW/dt = F · v", description: "Power as rate of work or force dot velocity", vars: "P=power (W)" },
                    Equation { formula: "P_avg = W/Δt", description: "Average power over a time interval", vars: "" },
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
                    Equation { formula: "Σp_before = Σp_after", description: "Total momentum conserved when no external force", vars: "" },
                    Equation { formula: "m₁v₁ + m₂v₂ = m₁v₁' + m₂v₂'", description: "Momentum conservation for two-body collision", vars: "primes denote post-collision velocities" },
                ],
            },
            EqGroup {
                name: "Elastic & Inelastic Collisions",
                equations: &[
                    Equation { formula: "½m₁v₁² + ½m₂v₂² = ½m₁v₁'² + ½m₂v₂'²", description: "KE conserved only in elastic collisions", vars: "" },
                    Equation { formula: "v₁' = ((m₁−m₂)v₁ + 2m₂v₂)/(m₁+m₂)", description: "Post-collision velocity of object 1 (elastic)", vars: "" },
                    Equation { formula: "v_f = (m₁v₁ + m₂v₂)/(m₁+m₂)", description: "Final velocity in perfectly inelastic collision", vars: "" },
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
                    Equation { formula: "ω = dθ/dt", description: "Angular velocity as derivative of angle", vars: "ω=angular velocity (rad/s), θ=angle (rad)" },
                    Equation { formula: "α = dω/dt", description: "Angular acceleration as derivative of angular velocity", vars: "α=angular acceleration (rad/s²)" },
                    Equation { formula: "ω = ω₀ + αt", description: "Angular velocity with constant angular acceleration", vars: "" },
                    Equation { formula: "θ = θ₀ + ω₀t + ½αt²", description: "Angular position with constant angular acceleration", vars: "" },
                    Equation { formula: "v = rω", description: "Tangential velocity from angular velocity", vars: "r=radius" },
                    Equation { formula: "a_t = rα", description: "Tangential acceleration", vars: "" },
                    Equation { formula: "a_c = v²/r = ω²r", description: "Centripetal acceleration toward axis", vars: "" },
                ],
            },
            EqGroup {
                name: "Torque & Moment of Inertia",
                equations: &[
                    Equation { formula: "τ = r × F = rF sinθ", description: "Torque as cross product of radius and force", vars: "τ=torque (N·m)" },
                    Equation { formula: "τ_net = Iα", description: "Rotational analog of Newton's 2nd law", vars: "I=moment of inertia (kg·m²)" },
                    Equation { formula: "I = Σmᵢrᵢ²", description: "Moment of inertia (discrete masses)", vars: "" },
                    Equation { formula: "I = ∫r² dm", description: "Moment of inertia (continuous body)", vars: "" },
                    Equation { formula: "I_parallel = I_cm + Md²", description: "Parallel axis theorem", vars: "d=distance from CM to new axis" },
                ],
            },
            EqGroup {
                name: "Common Moments of Inertia",
                equations: &[
                    Equation { formula: "I_rod_cm = (1/12)ML²", description: "Thin rod about center", vars: "L=length" },
                    Equation { formula: "I_rod_end = (1/3)ML²", description: "Thin rod about one end", vars: "" },
                    Equation { formula: "I_disk = ½MR²", description: "Solid disk or cylinder about center axis", vars: "R=radius" },
                    Equation { formula: "I_sphere = (2/5)MR²", description: "Solid sphere about diameter", vars: "" },
                    Equation { formula: "I_hoop = MR²", description: "Thin hoop about center axis", vars: "" },
                ],
            },
            EqGroup {
                name: "Angular Momentum",
                equations: &[
                    Equation { formula: "L = Iω", description: "Angular momentum of a rigid body", vars: "L=angular momentum (kg·m²/s)" },
                    Equation { formula: "L = r × p", description: "Angular momentum of a point mass", vars: "" },
                    Equation { formula: "τ_net = dL/dt", description: "Net torque as rate of change of angular momentum", vars: "" },
                    Equation { formula: "ΣL = const (no external torque)", description: "Conservation of angular momentum", vars: "" },
                    Equation { formula: "KE_rot = ½Iω²", description: "Rotational kinetic energy", vars: "" },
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
                    Equation { formula: "x(t) = A cos(ωt + φ)", description: "Position in SHM as function of time", vars: "A=amplitude, φ=phase constant" },
                    Equation { formula: "v(t) = −Aω sin(ωt + φ)", description: "Velocity in SHM", vars: "" },
                    Equation { formula: "a(t) = −Aω² cos(ωt + φ)", description: "Acceleration in SHM", vars: "" },
                    Equation { formula: "a = −ω²x", description: "Defining condition for SHM: acceleration proportional to −x", vars: "" },
                    Equation { formula: "T = 2π/ω = 1/f", description: "Period and frequency relationship", vars: "T=period (s), f=frequency (Hz)" },
                ],
            },
            EqGroup {
                name: "Spring-Mass System",
                equations: &[
                    Equation { formula: "ω = √(k/m)", description: "Angular frequency of spring-mass SHM", vars: "" },
                    Equation { formula: "T = 2π√(m/k)", description: "Period of spring-mass system", vars: "" },
                    Equation { formula: "E = ½kA²", description: "Total mechanical energy in spring SHM", vars: "" },
                ],
            },
            EqGroup {
                name: "Simple Pendulum",
                equations: &[
                    Equation { formula: "ω ≈ √(g/L)", description: "Angular frequency of simple pendulum (small angles)", vars: "L=length" },
                    Equation { formula: "T ≈ 2π√(L/g)", description: "Period of simple pendulum (small angles)", vars: "" },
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
                    Equation { formula: "F_g = Gm₁m₂/r²", description: "Gravitational force between two point masses", vars: "G=6.674×10⁻¹¹ N·m²/kg²" },
                    Equation { formula: "g = GM/r²", description: "Gravitational field strength at distance r from mass M", vars: "" },
                    Equation { formula: "U_grav = −Gm₁m₂/r", description: "Gravitational potential energy (zero at infinity)", vars: "" },
                ],
            },
            EqGroup {
                name: "Orbital Mechanics",
                equations: &[
                    Equation { formula: "v_orbit = √(GM/r)", description: "Circular orbital speed", vars: "r=orbital radius" },
                    Equation { formula: "v_escape = √(2GM/r)", description: "Escape velocity from surface", vars: "" },
                    Equation { formula: "T² = (4π²/GM) r³", description: "Kepler's 3rd law: T² proportional to r³", vars: "" },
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
                    Equation { formula: "F = kq₁q₂/r²", description: "Coulomb's law: force between point charges", vars: "k=8.99×10⁹ N·m²/C²" },
                    Equation { formula: "E = kq/r²", description: "Electric field magnitude from a point charge", vars: "E=electric field (N/C)" },
                    Equation { formula: "E = F/q₀", description: "Definition of electric field via test charge", vars: "q₀=test charge" },
                    Equation { formula: "E_net = ΣEᵢ (superposition)", description: "Electric fields add by superposition", vars: "" },
                ],
            },
            EqGroup {
                name: "Gauss's Law",
                equations: &[
                    Equation { formula: "ΦE = ∮E · dA = Q_enc/ε₀", description: "Gauss's law: electric flux through closed surface", vars: "ε₀=8.85×10⁻¹² C²/(N·m²), Q_enc=enclosed charge" },
                    Equation { formula: "E = σ/ε₀ (infinite plane)", description: "Field from infinite sheet of charge density σ", vars: "σ=surface charge density" },
                    Equation { formula: "E = λ/(2πε₀r) (line charge)", description: "Field from infinite line charge", vars: "λ=linear charge density" },
                    Equation { formula: "E = Q/(4πε₀r²) (outside sphere)", description: "Field outside a uniformly charged sphere", vars: "" },
                    Equation { formula: "E = 0 (inside conductor)", description: "Electric field is zero inside a conductor in equilibrium", vars: "" },
                ],
            },
            EqGroup {
                name: "Electric Potential",
                equations: &[
                    Equation { formula: "V = kq/r", description: "Electric potential from a point charge", vars: "V=electric potential (V)" },
                    Equation { formula: "V = W/q = U/q", description: "Potential as work per unit charge", vars: "" },
                    Equation { formula: "ΔV = −∫E · dl", description: "Potential difference as line integral of E", vars: "" },
                    Equation { formula: "E = −dV/dx", description: "Electric field as negative gradient of potential (1D)", vars: "" },
                    Equation { formula: "U = qV = kq₁q₂/r", description: "Electric potential energy of a charge in a field", vars: "" },
                ],
            },
            EqGroup {
                name: "Capacitors",
                equations: &[
                    Equation { formula: "C = Q/V", description: "Definition of capacitance", vars: "C=capacitance (F)" },
                    Equation { formula: "C_parallel = ε₀A/d", description: "Capacitance of a parallel-plate capacitor", vars: "A=plate area, d=separation" },
                    Equation { formula: "U_C = ½CV² = Q²/(2C)", description: "Energy stored in a capacitor", vars: "" },
                    Equation { formula: "C_series: 1/C = Σ(1/Cᵢ)", description: "Capacitors in series", vars: "" },
                    Equation { formula: "C_parallel: C = ΣCᵢ", description: "Capacitors in parallel", vars: "" },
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
                    Equation { formula: "V = IR", description: "Ohm's law", vars: "V=voltage (V), I=current (A), R=resistance (Ω)" },
                    Equation { formula: "R = ρL/A", description: "Resistance from resistivity, length, and cross-section", vars: "ρ=resistivity (Ω·m), L=length, A=area" },
                    Equation { formula: "P = IV = I²R = V²/R", description: "Power dissipated in a resistor", vars: "P=power (W)" },
                    Equation { formula: "R_series = ΣRᵢ", description: "Resistors in series", vars: "" },
                    Equation { formula: "1/R_parallel = Σ(1/Rᵢ)", description: "Resistors in parallel", vars: "" },
                ],
            },
            EqGroup {
                name: "Kirchhoff's Laws",
                equations: &[
                    Equation { formula: "ΣI_in = ΣI_out (KCL)", description: "Kirchhoff's Current Law: current conserved at a node", vars: "" },
                    Equation { formula: "ΣV_loop = 0 (KVL)", description: "Kirchhoff's Voltage Law: voltage sum around any loop is zero", vars: "" },
                ],
            },
            EqGroup {
                name: "RC Circuits",
                equations: &[
                    Equation { formula: "τ = RC", description: "Time constant of an RC circuit", vars: "τ=time constant (s)" },
                    Equation { formula: "Q(t) = Cε(1 − e^(−t/τ))", description: "Charge buildup on capacitor during charging", vars: "ε=EMF source voltage" },
                    Equation { formula: "I(t) = (ε/R) e^(−t/τ)", description: "Current during RC charging", vars: "" },
                    Equation { formula: "Q(t) = Q₀ e^(−t/τ)", description: "Charge decay during RC discharging", vars: "" },
                ],
            },
            EqGroup {
                name: "RL Circuits",
                equations: &[
                    Equation { formula: "τ = L/R", description: "Time constant of an RL circuit", vars: "L=inductance (H)" },
                    Equation { formula: "I(t) = (ε/R)(1 − e^(−t/τ))", description: "Current buildup in RL circuit from zero", vars: "" },
                    Equation { formula: "I(t) = I₀ e^(−Rt/L)", description: "Current decay in RL circuit (source removed)", vars: "" },
                ],
            },
            EqGroup {
                name: "LC Oscillations",
                equations: &[
                    Equation { formula: "ω₀ = 1/√(LC)", description: "Natural angular frequency of LC oscillator", vars: "" },
                    Equation { formula: "T = 2π√(LC)", description: "Period of LC oscillations", vars: "" },
                    Equation { formula: "Q(t) = Q_max cos(ω₀t + φ)", description: "Charge oscillation in an ideal LC circuit", vars: "" },
                    Equation { formula: "U_total = ½LI² + Q²/(2C) = const", description: "Total energy conserved in LC circuit", vars: "" },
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
                    Equation { formula: "F = qv × B", description: "Lorentz force on a moving charge", vars: "B=magnetic field (T)" },
                    Equation { formula: "F = IL × B", description: "Force on a current-carrying wire in a field", vars: "L=length vector along current" },
                    Equation { formula: "r = mv/(|q|B)", description: "Radius of circular motion of a charge in B field", vars: "" },
                    Equation { formula: "τ = μ × B = NIAB sinθ", description: "Torque on a magnetic dipole / current loop", vars: "μ=magnetic moment, N=turns, A=area" },
                ],
            },
            EqGroup {
                name: "Biot-Savart Law",
                equations: &[
                    Equation { formula: "dB = (μ₀/4π)(I dl × r̂)/r²", description: "Biot-Savart law: differential B from current element", vars: "μ₀=4π×10⁻⁷ T·m/A" },
                    Equation { formula: "B = μ₀I/(2πr)  (infinite wire)", description: "Magnetic field from a long straight wire", vars: "" },
                    Equation { formula: "B = μ₀I/(2R)  (center of loop)", description: "Magnetic field at center of a circular current loop", vars: "R=loop radius" },
                ],
            },
            EqGroup {
                name: "Ampere's Law",
                equations: &[
                    Equation { formula: "∮B · dl = μ₀I_enc", description: "Ampere's law in integral form", vars: "I_enc=current enclosed by Amperian loop" },
                    Equation { formula: "B = μ₀nI  (solenoid)", description: "Field inside an ideal solenoid", vars: "n=turns per unit length" },
                    Equation { formula: "B = μ₀NI/(2πr)  (toroid)", description: "Field inside a toroid", vars: "N=total turns" },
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
                    Equation { formula: "ε = −dΦ_B/dt", description: "Faraday's law: induced EMF from changing magnetic flux", vars: "ε=induced EMF (V), Φ_B=magnetic flux (Wb)" },
                    Equation { formula: "ΦB = ∫B · dA = BA cosθ", description: "Magnetic flux through a surface", vars: "" },
                    Equation { formula: "ε = −N dΦ_B/dt", description: "Faraday's law for a coil of N turns", vars: "N=number of turns" },
                ],
            },
            EqGroup {
                name: "Lenz's Law & Motional EMF",
                equations: &[
                    Equation { formula: "ε_motional = (v × B) · L", description: "EMF induced by a conductor moving through B field", vars: "v=velocity, L=length of conductor" },
                    Equation { formula: "ε = BLv", description: "Motional EMF for straight conductor perpendicular to B", vars: "" },
                ],
            },
            EqGroup {
                name: "Self-Inductance",
                equations: &[
                    Equation { formula: "ε_L = −L dI/dt", description: "Self-induced EMF in an inductor", vars: "L=self-inductance (H)" },
                    Equation { formula: "L = NΦ_B/I", description: "Inductance defined by flux linkage", vars: "" },
                    Equation { formula: "L_solenoid = μ₀n²V", description: "Inductance of a solenoid", vars: "n=turns/length, V=volume" },
                    Equation { formula: "U_L = ½LI²", description: "Energy stored in inductor's magnetic field", vars: "" },
                ],
            },
        ],
    },
];
