"""Cross-check the gauge-twisted Dirac square and effective pair-fluid source."""

from math import sqrt

from lord_rest import SIGMA, add, inv, mm
from pairing import report
from relic import GAMMA, bar, mv, u_spinor


def scale(s, matrix):
    return [[s * a for a in row] for row in matrix]


def tensor(a, b):
    return [[x * y for x in ar for y in br] for ar in a for br in b]


def action(matrix, vector):
    return [sum(x * y for x, y in zip(row, vector)) for row in matrix]


def combine(*vectors):
    return [sum(column) for column in zip(*vectors)]


def minus(a, b):
    return combine(a, [-v for v in b])


def dirac_test():
    t, x, y, z = 0.3, -0.2, 0.4, -0.1
    a, a1, a2 = 1 + t*t, 2*t, 2
    sigma = [scale(-0.5j, m) for m in SIGMA[1:]]
    ident2, ident4 = SIGMA[0], mm(GAMMA[0], GAMMA[0])
    gamma = [tensor(scale(1 if mu == 0 else 1/a, g), ident2) for mu, g in enumerate(GAMMA)]
    gauge = [scale(1+t, sigma[0]), add(scale(x, sigma[1]), scale(t, sigma[2])),
             add(scale(t*y, sigma[0]), sigma[1]), scale(x*z, sigma[2])]
    dgauge = {(0, 0): sigma[0], (0, 1): sigma[2], (0, 2): scale(y, sigma[0]),
              (1, 1): sigma[1], (1, 3): scale(z, sigma[2]), (2, 2): scale(t, sigma[0]),
              (3, 3): scale(x, sigma[2])}
    zero2 = scale(0, ident2)
    spin = [scale(0, ident4)] + [mm(GAMMA[0], g) for g in GAMMA[1:]]
    conn = [add(tensor(scale(a1/2, s), ident2), tensor(ident4, g)) for s, g in zip(spin, gauge)]
    j = range(1, 9)
    test = [k + (k+1)*t + 1j*k*x + y*z + k*t*x + z*z for k in j]
    d = [[k+1+k*x for k in j], [1j*k+k*t for k in j], [z]*8, [y+2*z]*8]
    dd = {(0, 1): list(j), (1, 0): list(j), (2, 3): [1]*8, (3, 2): [1]*8, (3, 3): [2]*8}
    first = [combine(v, action(c, test)) for v, c in zip(d, conn)]

    def second(mu, nu):
        derivative = tensor(ident4, dgauge.get((mu, nu), zero2))
        if mu == 0:
            derivative = add(derivative, tensor(scale(a2/2, spin[nu]), ident2))
        return combine(dd.get((mu, nu), [0]*8), action(derivative, test),
                       action(conn[nu], d[mu]), action(conn[mu], first[nu]))

    lap = combine(second(0, 0), *[[-v/(a*a) for v in second(j, j)] for j in range(1, 4)],
                  [3*a1/a*v for v in first[0]])
    twice = combine(*(action(mm(gamma[m], gamma[n]), second(m, n))
                      for m in range(4) for n in range(4)),
                    *(action(mm(gamma[m], add(mm(conn[m], gamma[n]), mm(gamma[n], conn[m]), -1)), first[n])
                      for m in range(4) for n in range(4)),
                    *[action(scale(-a1/a, mm(gamma[0], gamma[j])), first[j])
                      for j in range(1, 4)])
    ricci = -6 * (a2/a + (a1/a)**2)
    metric_part = combine(lap, [-ricci*v/4 for v in test])
    pauli = []
    for m in range(4):
        for n in range(m + 1, 4):
            curvature = add(add(dgauge.get((m, n), zero2), dgauge.get((n, m), zero2), -1),
                            add(mm(gauge[m], gauge[n]), mm(gauge[n], gauge[m]), -1))
            pauli.append(action(mm(mm(gamma[m], gamma[n]), tensor(ident4, curvature)), test))
    mismatch = max(map(abs, minus(twice, combine(metric_part, *pauli))))
    omitted = max(map(abs, minus(twice, metric_part)))
    report("SR2-U1", mismatch < 2e-12 and omitted > 1,
           f"Direct twisted Dirac square on a curved FLRW spinor sample agrees with "
           f"the covariant Laplacian minus R/4 plus the non-Abelian term to {mismatch:.3g}; "
           f"omitting gauge curvature leaves residual {omitted:.3g}")


def fluid_test():
    # Vary the inverse metric in a direction with temporal, spatial and mixed entries.
    mass, coupling = 2.0, 0.7
    gi = [[2.0, .25, 0., 0.], [.25, -1., 0., 0.], [0., 0., -2., 0.], [0., 0., 0., -.5]]
    tangent = [[.3, .11, 0., 0.], [.11, -.07, 0., 0.], [0., 0., .32, 0.], [0., 0., 0., 0.]]
    q = [2.0, -.1, .2, 0.]

    def source(metric):
        speed = sqrt(sum(a * b for a, b in zip(q, action(metric, q))))
        volume = 1 / sqrt(-(metric[0][0] * metric[1][1] - metric[0][1]**2) * metric[2][2] * metric[3][3])
        return speed, volume, (speed - mass)**2 / (4 * coupling)

    speed, volume, press = source(gi)
    density = (speed - mass)/(2*coupling)
    energy = mass*density + coupling*density**2
    g = inv(gi)
    stress = [[density*q[i]*q[j]/speed - press*g[i][j] for j in range(4)] for i in range(4)]
    metric_derivative = volume/2 * sum(stress[i][j]*tangent[i][j] for i in range(4) for j in range(4))

    def action_density(step):
        _, volume, press = source(add(gi, tangent, step))
        return volume * press

    step = 1e-5
    numerical = (action_density(step) - action_density(-step))/(2*step)
    variation = abs(numerical - metric_derivative)
    eos = max(abs(energy - (density * speed - press)), abs(press - coupling * density**2))
    report("SR2-U2", variation < 1e-10 and eos < 1e-14,
           f"Variation of the phase-fluid pressure action with a mixed metric gives the "
           f"perfect-fluid stress contraction within {variation:.3g}; Legendre EOS residual {eos:.3g}")


def spinor_stress():
    mass, momentum = 1.7, (0.2, -0.3, 0.41)
    p = (sqrt(mass*mass + sum(x*x for x in momentum)), *momentum)
    lower = (p[0], *(-x for x in p[1:]))
    spinor = u_spinor(p, 0, mass)
    current = [(1 if i == 0 else -1)*sum(a*b for a, b in zip(bar(spinor), mv(gamma, spinor)))
               for i, gamma in enumerate(GAMMA)]
    error = max(abs((current[i]*lower[j]+current[j]*lower[i])/2 - 2*lower[i]*lower[j])
                for i in range(4) for j in range(4))
    report("SR2-U3", error < 1e-14,
           f"Free on-shell Dirac plane wave checks the symmetric stress normalization "
           f"2 p_mu p_nu with residual {error:.3g}")


if __name__ == "__main__":
    print("id\tverdict\tdetail")
    dirac_test()
    fluid_test()
    spinor_stress()
