local V = {}

local sqrt = math.sqrt

function V.dot(ax, ay, az, bx, by, bz) return ax * bx + ay * by + az * bz end

function V.cross(ax, ay, az, bx, by, bz)
    return ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx
end

function V.len(x, y, z) return sqrt(x * x + y * y + z * z) end

function V.norm(x, y, z)
    local n = sqrt(x * x + y * y + z * z)
    if n < 1e-12 then return 0, 0, 0, 0 end
    return x / n, y / n, z / n, n
end

function V.qconj(i, j, k, r) return -i, -j, -k, r end

function V.qmul(ai, aj, ak, ar, bi, bj, bk, br)
    return ar * bi + ai * br + aj * bk - ak * bj,
           ar * bj - ai * bk + aj * br + ak * bi,
           ar * bk + ai * bj - aj * bi + ak * br,
           ar * br - ai * bi - aj * bj - ak * bk
end

function V.qrot(qi, qj, qk, qr, x, y, z)
    local tx, ty, tz = 2.0 * (qj * z - qk * y), 2.0 * (qk * x - qi * z), 2.0 * (qi * y - qj * x)
    return x + qr * tx + (qj * tz - qk * ty), y + qr * ty + (qk * tx - qi * tz), z + qr * tz + (qi * ty - qj * tx)
end

function V.qnorm(i, j, k, r)
    local n = sqrt(i * i + j * j + k * k + r * r)
    if n < 1e-12 then return 0, 0, 0, 1 end
    return i / n, j / n, k / n, r / n
end

function V.qbasis(xx, xy, xz, yx, yy, yz, zx, zy, zz)
    local m00, m01, m02 = xx, yx, zx
    local m10, m11, m12 = xy, yy, zy
    local m20, m21, m22 = xz, yz, zz
    local tr = m00 + m11 + m22
    local i, j, k, r
    if tr > 0 then
        local s = sqrt(tr + 1.0) * 2
        r = 0.25 * s
        i = (m21 - m12) / s
        j = (m02 - m20) / s
        k = (m10 - m01) / s
    elseif m00 > m11 and m00 > m22 then
        local s = sqrt(1.0 + m00 - m11 - m22) * 2
        r = (m21 - m12) / s
        i = 0.25 * s
        j = (m01 + m10) / s
        k = (m02 + m20) / s
    elseif m11 > m22 then
        local s = sqrt(1.0 + m11 - m00 - m22) * 2
        r = (m02 - m20) / s
        i = (m01 + m10) / s
        j = 0.25 * s
        k = (m12 + m21) / s
    else
        local s = sqrt(1.0 + m22 - m00 - m11) * 2
        r = (m10 - m01) / s
        i = (m02 + m20) / s
        j = (m12 + m21) / s
        k = 0.25 * s
    end
    return V.qnorm(i, j, k, r)
end

function V.frameYZ(yx, yy, yz, hx, hy, hz)
    local d = yx * hx + yy * hy + yz * hz
    local zx, zy, zz, n = V.norm(hx - d * yx, hy - d * yy, hz - d * yz)
    if n < 1e-6 then
        local ax, ay, az = 1, 0, 0
        if math.abs(yx) > 0.9 then ax, ay, az = 0, 0, 1 end
        d = yx * ax + yy * ay + yz * az
        zx, zy, zz = V.norm(ax - d * yx, ay - d * yy, az - d * yz)
    end
    local xx, xy, xz = V.cross(yx, yy, yz, zx, zy, zz)
    return V.qbasis(xx, xy, xz, yx, yy, yz, zx, zy, zz)
end

function V.qfromY(dx, dy, dz)
    local c = dy                                     -- dot(+Y, d)
    if c < -0.5 then
        local ai, aj, ak, ar = V.qnorm(-dz, 0, dx, 1 - dy)
        return V.qmul(ai, aj, ak, ar, 0, 0, 1, 0)
    end
    return V.qnorm(dz, 0, -dx, 1 + c)
end

function V.qslerp(ai, aj, ak, ar, bi, bj, bk, br, t)
    local d = ai * bi + aj * bj + ak * bk + ar * br
    if d < 0 then d = -d; bi, bj, bk, br = -bi, -bj, -bk, -br end
    local wa, wb = 1 - t, t
    if d < 0.9995 then
        local th = math.acos(d)
        local sn = math.sin(th)
        wa, wb = math.sin((1 - t) * th) / sn, math.sin(t * th) / sn
    end
    return V.qnorm(ai * wa + bi * wb, aj * wa + bj * wb, ak * wa + bk * wb, ar * wa + br * wb)
end

function V.apply(px, py, pz, qi, qj, qk, qr, x, y, z)
    local rx, ry, rz = V.qrot(qi, qj, qk, qr, x, y, z)
    return px + rx, py + ry, pz + rz
end

function V.into(px, py, pz, qi, qj, qk, qr, x, y, z)
    return V.qrot(-qi, -qj, -qk, qr, x - px, y - py, z - pz)
end

function V.clamp(x, a, b) if x < a then return a elseif x > b then return b end return x end

function V.smooth(t)
    t = V.clamp(t, 0, 1)
    return t * t * (3 - 2 * t)
end

return V
