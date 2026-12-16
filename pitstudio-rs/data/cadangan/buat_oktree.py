"""Block model .mdl v4 octree REKAAN di area pit demo K: akar tunggal 640 x 640 x 320 m (level 7 = sub-blok minimum 5 x 5 x 2,5 m);
blok induk level 4 (40 x 40 x 20 m) dipecah acak ke level 5 / 6 / 7. Atribut au (kadar, berlapis + acak) dan sg."""
import struct, random, sys
L, mn = 7, (5.0, 5.0, 2.5)
RT = tuple(v * 2 ** L for v in mn)
O = (500560.0, 9100320.0, 200.0)
rnd = random.Random(23)
i32, f64 = (lambda v: struct.pack('>i', v)), (lambda v: struct.pack('>d', v))
H = [b'### Block Model ###\nVersion 4.0\n', b'\0', b'oktree_k.mdl', b'\0', b'\0', bytes(12)]
for v in O + RT + RT: H.append(f64(v))
H += [i32(0), i32(2)]
for n, dflt in (('au', 0.0), ('sg', 2.5)): H += [n.encode(), b'\0', i32(0), i32(2), i32(2), f64(dflt), b'\0']
H.append(i32(0)); out = bytearray(b''.join(H)); nb = 0
def rec(lv, ix, iy, iz):
    global nb
    dg = ixb = 0
    for l in range(1, lv + 1):
        b = lv - l; d = (((ix >> b) & 1) << 2) | (((iy >> b) & 1) << 1) | ((iz >> b) & 1)
        if l <= 3: dg |= d << (3 * (l - 1))
        else: ixb |= d << (3 * (l - 4))
    s = [RT[a] * 2.0 ** -lv for a in range(3)]
    x, y, z = (O[0] + (ix + .5) * s[0], O[1] + (iy + .5) * s[1], O[2] + (iz + .5) * s[2])
    au = max(0.0, 0.3 + 1.2 * ((z - 240) / 120) + 0.6 * ((x - 500800) / 200) + rnd.uniform(-0.5, 0.8))
    out.extend(struct.pack('>II', (ixb << 14) | (dg << 5) | lv, 0) + f64(round(au, 4)) + f64(2.4 + rnd.uniform(0, 0.4))); nb += 1
def pecah(lv, ix, iy, iz):
    if lv < L and rnd.random() < {4: 0.55, 5: 0.45, 6: 0.35}[lv]:
        for a in range(2):
            for b in range(2):
                for c in range(2): pecah(lv + 1, 2 * ix + a, 2 * iy + b, 2 * iz + c)
    else: rec(lv, ix, iy, iz)
s4 = [RT[a] / 16 for a in range(3)]  # 40 x 40 x 20
for ix in range(int((500660 - O[0]) // s4[0]), int((500990 - O[0]) // s4[0]) + 1):
    for iy in range(int((9100420 - O[1]) // s4[1]), int((9100720 - O[1]) // s4[1]) + 1):
        for iz in range(int((230 - O[2]) // s4[2]), int((370 - O[2]) // s4[2]) + 1): pecah(4, ix, iy, iz)
out += b'\xff' * 8 + bytes(16)
open(sys.argv[1], 'wb').write(bytes(out)); print(nb, 'blok', len(out), 'byte')
