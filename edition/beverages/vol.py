import numpy as np


def calc(P, T):
    a, b, c = P[T].transpose(1, 0, 2)
    norm = np.cross(b - a, c - a) * 0.5

    def volume(axis):
        u = P @ axis
        vals = np.sort(u[T], axis=1)
        l, m, h = vals.T
        mean = vals.mean(1)
        fac = norm @ axis
        bot = fac / (3 * np.maximum(1e-22, (m - l) * (h - l)))
        top = fac / (3 * np.maximum(1e-22, (h - l) * (h - m)))

        def f(d):
            low = (l < d) & (m >= d)
            hi = (m < d) & (h > d)
            sel = m < d
            return fac[sel] @ (mean[sel] - d) - bot[low] @ (d - l[low]) ** 3 - top[hi] @ (h[hi] - d) ** 3

        return f, l.min(), h.max()

    return volume
