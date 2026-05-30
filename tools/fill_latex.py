#!/usr/bin/env python3
"""One-shot migration: fill the `latex:` field of each Equation in data.rs,
keyed by its exact (Unicode) `formula` string. Re-runnable & idempotent."""
import re, pathlib

DATA = pathlib.Path(__file__).resolve().parent.parent / "src/equations/data.rs"

M = {
    # Kinematics — Linear
    "v = v₀ + at": r"v = v_0 + at",
    "x = x₀ + v₀t + ½at²": r"x = x_0 + v_0 t + \tfrac{1}{2}at^2",
    "v² = v₀² + 2a(x − x₀)": r"v^2 = v_0^2 + 2a(x - x_0)",
    "Δx = ∫v(t) dt": r"\Delta x = \int v(t)\,dt",
    "a = dv/dt = d²x/dt²": r"a = \dfrac{dv}{dt} = \dfrac{d^2x}{dt^2}",
    "v̄ = Δx/Δt": r"\bar{v} = \dfrac{\Delta x}{\Delta t}",
    "x_cm = Σmᵢxᵢ / Σmᵢ": r"x_{cm} = \dfrac{\sum m_i x_i}{\sum m_i}",
    "v_cm = Σmᵢvᵢ / Σmᵢ": r"v_{cm} = \dfrac{\sum m_i v_i}{\sum m_i}",
    # Kinematics — Projectile
    "x(t) = x₀ + v₀cosθ · t": r"x(t) = x_0 + v_0\cos\theta\cdot t",
    "y(t) = y₀ + v₀sinθ · t − ½gt²": r"y(t) = y_0 + v_0\sin\theta\cdot t - \tfrac{1}{2}gt^2",
    "vₓ = v₀cosθ": r"v_x = v_0\cos\theta",
    "vᵧ = v₀sinθ − gt": r"v_y = v_0\sin\theta - gt",
    "R = v₀²sin(2θ)/g": r"R = \dfrac{v_0^2\sin(2\theta)}{g}",
    # Force — Newton's Laws
    "F_net = ma": r"F_{net} = ma",
    "F₁₂ = −F₂₁": r"F_{12} = -F_{21}",
    "p = mv": r"p = mv",
    "F_net = dp/dt": r"F_{net} = \dfrac{dp}{dt}",
    "J = ΔP = ∫F dt": r"J = \Delta p = \int F\,dt",
    # Force — Friction
    "f_s ≤ μ_s N": r"f_s \le \mu_s N",
    "f_k = μ_k N": r"f_k = \mu_k N",
    "N = mg cosθ": r"N = mg\cos\theta",
    # Force — Springs
    "F_spring = −kx": r"F_{spring} = -kx",
    "U_spring = ½kx²": r"U_{spring} = \tfrac{1}{2}kx^2",
    # Energy — Work & KE
    "W = ∫F · ds = Fd cosθ": r"W = \int \vec{F}\cdot d\vec{s} = Fd\cos\theta",
    "W_net = ΔKE": r"W_{net} = \Delta KE",
    "KE = ½mv²": r"KE = \tfrac{1}{2}mv^2",
    # Energy — PE
    "U_grav = mgh": r"U_{grav} = mgh",
    "F = −dU/dx": r"F = -\dfrac{dU}{dx}",
    "E_mech = KE + U = const": r"E_{mech} = KE + U = \text{const}",
    # Energy — Power
    "P = dW/dt = F · v": r"P = \dfrac{dW}{dt} = \vec{F}\cdot\vec{v}",
    "P_avg = W/Δt": r"P_{avg} = \dfrac{W}{\Delta t}",
    # Momentum — Conservation
    "Σp_before = Σp_after": r"\sum p_{before} = \sum p_{after}",
    "m₁v₁ + m₂v₂ = m₁v₁' + m₂v₂'": r"m_1 v_1 + m_2 v_2 = m_1 v_1' + m_2 v_2'",
    # Momentum — Collisions
    "½m₁v₁² + ½m₂v₂² = ½m₁v₁'² + ½m₂v₂'²":
        r"\tfrac{1}{2}m_1 v_1^2 + \tfrac{1}{2}m_2 v_2^2 = \tfrac{1}{2}m_1 v_1'^2 + \tfrac{1}{2}m_2 v_2'^2",
    "v₁' = ((m₁−m₂)v₁ + 2m₂v₂)/(m₁+m₂)":
        r"v_1' = \dfrac{(m_1 - m_2)v_1 + 2m_2 v_2}{m_1 + m_2}",
    "v_f = (m₁v₁ + m₂v₂)/(m₁+m₂)": r"v_f = \dfrac{m_1 v_1 + m_2 v_2}{m_1 + m_2}",
    # Rotation — Angular Kinematics
    "ω = dθ/dt": r"\omega = \dfrac{d\theta}{dt}",
    "α = dω/dt": r"\alpha = \dfrac{d\omega}{dt}",
    "ω = ω₀ + αt": r"\omega = \omega_0 + \alpha t",
    "θ = θ₀ + ω₀t + ½αt²": r"\theta = \theta_0 + \omega_0 t + \tfrac{1}{2}\alpha t^2",
    "v = rω": r"v = r\omega",
    "a_t = rα": r"a_t = r\alpha",
    "a_c = v²/r = ω²r": r"a_c = \dfrac{v^2}{r} = \omega^2 r",
    # Rotation — Torque & I
    "τ = r × F = rF sinθ": r"\tau = \vec{r}\times\vec{F} = rF\sin\theta",
    "τ_net = Iα": r"\tau_{net} = I\alpha",
    "I = Σmᵢrᵢ²": r"I = \sum m_i r_i^2",
    "I = ∫r² dm": r"I = \int r^2\,dm",
    "I_parallel = I_cm + Md²": r"I_{parallel} = I_{cm} + Md^2",
    # Rotation — Common Moments
    "I_rod_cm = (1/12)ML²": r"I_{rod,cm} = \tfrac{1}{12}ML^2",
    "I_rod_end = (1/3)ML²": r"I_{rod,end} = \tfrac{1}{3}ML^2",
    "I_disk = ½MR²": r"I_{disk} = \tfrac{1}{2}MR^2",
    "I_sphere = (2/5)MR²": r"I_{sphere} = \tfrac{2}{5}MR^2",
    "I_hoop = MR²": r"I_{hoop} = MR^2",
    # Rotation — Angular Momentum
    "L = Iω": r"L = I\omega",
    "L = r × p": r"\vec{L} = \vec{r}\times\vec{p}",
    "τ_net = dL/dt": r"\tau_{net} = \dfrac{dL}{dt}",
    "ΣL = const (no external torque)": r"\sum L = \text{const}\quad(\text{no external torque})",
    "KE_rot = ½Iω²": r"KE_{rot} = \tfrac{1}{2}I\omega^2",
    # Oscillations — SHM
    "x(t) = A cos(ωt + φ)": r"x(t) = A\cos(\omega t + \varphi)",
    "v(t) = −Aω sin(ωt + φ)": r"v(t) = -A\omega\sin(\omega t + \varphi)",
    "a(t) = −Aω² cos(ωt + φ)": r"a(t) = -A\omega^2\cos(\omega t + \varphi)",
    "a = −ω²x": r"a = -\omega^2 x",
    "T = 2π/ω = 1/f": r"T = \dfrac{2\pi}{\omega} = \dfrac{1}{f}",
    # Oscillations — Spring-Mass
    "ω = √(k/m)": r"\omega = \sqrt{\dfrac{k}{m}}",
    "T = 2π√(m/k)": r"T = 2\pi\sqrt{\dfrac{m}{k}}",
    "E = ½kA²": r"E = \tfrac{1}{2}kA^2",
    # Oscillations — Pendulum
    "ω ≈ √(g/L)": r"\omega \approx \sqrt{\dfrac{g}{L}}",
    "T ≈ 2π√(L/g)": r"T \approx 2\pi\sqrt{\dfrac{L}{g}}",
    # Gravity — Newton's Law
    "F_g = Gm₁m₂/r²": r"F_g = \dfrac{Gm_1 m_2}{r^2}",
    "g = GM/r²": r"g = \dfrac{GM}{r^2}",
    "U_grav = −Gm₁m₂/r": r"U_{grav} = -\dfrac{Gm_1 m_2}{r}",
    # Gravity — Orbital
    "v_orbit = √(GM/r)": r"v_{orbit} = \sqrt{\dfrac{GM}{r}}",
    "v_escape = √(2GM/r)": r"v_{escape} = \sqrt{\dfrac{2GM}{r}}",
    "T² = (4π²/GM) r³": r"T^2 = \dfrac{4\pi^2}{GM}r^3",
    # E&M Fields — Coulomb
    "F = kq₁q₂/r²": r"F = \dfrac{kq_1 q_2}{r^2}",
    "E = kq/r²": r"E = \dfrac{kq}{r^2}",
    "E = F/q₀": r"E = \dfrac{F}{q_0}",
    "E_net = ΣEᵢ (superposition)": r"\vec{E}_{net} = \sum \vec{E}_i",
    # E&M Fields — Gauss
    "ΦE = ∮E · dA = Q_enc/ε₀": r"\Phi_E = \oint \vec{E}\cdot d\vec{A} = \dfrac{Q_{enc}}{\varepsilon_0}",
    "E = σ/ε₀ (infinite plane)": r"E = \dfrac{\sigma}{\varepsilon_0}",
    "E = λ/(2πε₀r) (line charge)": r"E = \dfrac{\lambda}{2\pi\varepsilon_0 r}",
    "E = Q/(4πε₀r²) (outside sphere)": r"E = \dfrac{Q}{4\pi\varepsilon_0 r^2}",
    "E = 0 (inside conductor)": r"E = 0",
    # E&M Fields — Potential
    "V = kq/r": r"V = \dfrac{kq}{r}",
    "V = W/q = U/q": r"V = \dfrac{W}{q} = \dfrac{U}{q}",
    "ΔV = −∫E · dl": r"\Delta V = -\int \vec{E}\cdot d\vec{l}",
    "E = −dV/dx": r"E = -\dfrac{dV}{dx}",
    "U = qV = kq₁q₂/r": r"U = qV = \dfrac{kq_1 q_2}{r}",
    # E&M Fields — Capacitors
    "C = Q/V": r"C = \dfrac{Q}{V}",
    "C_parallel = ε₀A/d": r"C_{parallel} = \dfrac{\varepsilon_0 A}{d}",
    "U_C = ½CV² = Q²/(2C)": r"U_C = \tfrac{1}{2}CV^2 = \dfrac{Q^2}{2C}",
    "C_series: 1/C = Σ(1/Cᵢ)": r"\dfrac{1}{C_{series}} = \sum \dfrac{1}{C_i}",
    "C_parallel: C = ΣCᵢ": r"C_{parallel} = \sum C_i",
    # Circuits — Ohm
    "V = IR": r"V = IR",
    "R = ρL/A": r"R = \dfrac{\rho L}{A}",
    "P = IV = I²R = V²/R": r"P = IV = I^2 R = \dfrac{V^2}{R}",
    "R_series = ΣRᵢ": r"R_{series} = \sum R_i",
    "1/R_parallel = Σ(1/Rᵢ)": r"\dfrac{1}{R_{parallel}} = \sum \dfrac{1}{R_i}",
    # Circuits — Kirchhoff
    "ΣI_in = ΣI_out (KCL)": r"\sum I_{in} = \sum I_{out}",
    "ΣV_loop = 0 (KVL)": r"\sum V_{loop} = 0",
    # Circuits — RC
    "τ = RC": r"\tau = RC",
    "Q(t) = Cε(1 − e^(−t/τ))": r"Q(t) = C\varepsilon\left(1 - e^{-t/\tau}\right)",
    "I(t) = (ε/R) e^(−t/τ)": r"I(t) = \dfrac{\varepsilon}{R}e^{-t/\tau}",
    "Q(t) = Q₀ e^(−t/τ)": r"Q(t) = Q_0 e^{-t/\tau}",
    # Circuits — RL
    "τ = L/R": r"\tau = \dfrac{L}{R}",
    "I(t) = (ε/R)(1 − e^(−t/τ))": r"I(t) = \dfrac{\varepsilon}{R}\left(1 - e^{-t/\tau}\right)",
    "I(t) = I₀ e^(−Rt/L)": r"I(t) = I_0 e^{-Rt/L}",
    # Circuits — LC
    "ω₀ = 1/√(LC)": r"\omega_0 = \dfrac{1}{\sqrt{LC}}",
    "T = 2π√(LC)": r"T = 2\pi\sqrt{LC}",
    "Q(t) = Q_max cos(ω₀t + φ)": r"Q(t) = Q_{max}\cos(\omega_0 t + \varphi)",
    "U_total = ½LI² + Q²/(2C) = const": r"U_{total} = \tfrac{1}{2}LI^2 + \dfrac{Q^2}{2C} = \text{const}",
    # Magnetism — Force
    "F = qv × B": r"\vec{F} = q\vec{v}\times\vec{B}",
    "F = IL × B": r"\vec{F} = I\vec{L}\times\vec{B}",
    "r = mv/(|q|B)": r"r = \dfrac{mv}{|q|B}",
    "τ = μ × B = NIAB sinθ": r"\tau = \vec{\mu}\times\vec{B} = NIAB\sin\theta",
    # Magnetism — Biot-Savart
    "dB = (μ₀/4π)(I dl × r̂)/r²": r"d\vec{B} = \dfrac{\mu_0}{4\pi}\dfrac{I\,d\vec{l}\times\hat{r}}{r^2}",
    "B = μ₀I/(2πr)  (infinite wire)": r"B = \dfrac{\mu_0 I}{2\pi r}",
    "B = μ₀I/(2R)  (center of loop)": r"B = \dfrac{\mu_0 I}{2R}",
    # Magnetism — Ampere
    "∮B · dl = μ₀I_enc": r"\oint \vec{B}\cdot d\vec{l} = \mu_0 I_{enc}",
    "B = μ₀nI  (solenoid)": r"B = \mu_0 n I",
    "B = μ₀NI/(2πr)  (toroid)": r"B = \dfrac{\mu_0 N I}{2\pi r}",
    # Induction — Faraday
    "ε = −dΦ_B/dt": r"\varepsilon = -\dfrac{d\Phi_B}{dt}",
    "ΦB = ∫B · dA = BA cosθ": r"\Phi_B = \int \vec{B}\cdot d\vec{A} = BA\cos\theta",
    "ε = −N dΦ_B/dt": r"\varepsilon = -N\dfrac{d\Phi_B}{dt}",
    # Induction — Lenz / Motional
    "ε_motional = (v × B) · L": r"\varepsilon_{motional} = (\vec{v}\times\vec{B})\cdot\vec{L}",
    "ε = BLv": r"\varepsilon = BLv",
    # Induction — Self-Inductance
    "ε_L = −L dI/dt": r"\varepsilon_L = -L\dfrac{dI}{dt}",
    "L = NΦ_B/I": r"L = \dfrac{N\Phi_B}{I}",
    "L_solenoid = μ₀n²V": r"L_{solenoid} = \mu_0 n^2 V",
    "U_L = ½LI²": r"U_L = \tfrac{1}{2}LI^2",
}

src = DATA.read_text(encoding="utf8")
lines = src.splitlines(keepends=True)
formula_re = re.compile(r'formula: "([^"]*)"')
latex_re = re.compile(r'latex: (?:r#".*?"#|"[^"]*")')

filled, missing = 0, []
out = []
for line in lines:
    fm = formula_re.search(line)
    if fm and "Equation {" in line:
        formula = fm.group(1)
        if formula in M:
            line = latex_re.sub(lambda _: 'latex: r#"' + M[formula] + '"#', line)
            filled += 1
        else:
            missing.append(formula)
    out.append(line)

DATA.write_text("".join(out), encoding="utf8")
print(f"filled {filled} equations")
if missing:
    print(f"NO LATEX MAPPING for {len(missing)}:")
    for m in missing:
        print("   ", m)
