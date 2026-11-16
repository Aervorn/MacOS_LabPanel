# Icône de LabPanel (maison + baies serveur, palette « ardoise »).
# Usage : python3 make_icon.py puis rsvg-convert -w 1024 maison-ardoise.svg (le fond plein vient de frame(..., full=True)).
import math
PAL = {
 'graphite': dict(bg1='#30343B', bg2='#15181D', g1='#EEF1F5', g2='#B9C0CA', bay='#23272E', led='#4CC38A', seg=['#E3E7EC','#C9CFD7','#AEB6C1'], core='#3FA877'),
 'ardoise':  dict(bg1='#1F2D3D', bg2='#0B121B', g1='#DCE6F0', g2='#9FB1C4', bay='#15202C', led='#5AA9E6', seg=['#7FB6E3','#5A93C6','#3D74A6'], core='#D6E4F0'),
}
def frame(p, body, full=False):
    clip = '' if full else ' clip-path="url(#sq)"'
    sq = '<rect width="1024" height="1024"/>' if full else '<rect x="100" y="100" width="824" height="824" rx="185"/>'
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
<defs>
 <clipPath id="sq">{sq}</clipPath>
 <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{p['bg1']}"/><stop offset="1" stop-color="{p['bg2']}"/></linearGradient>
 <linearGradient id="gl" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{p['g1']}"/><stop offset="1" stop-color="{p['g2']}"/></linearGradient>
 <radialGradient id="hl" cx="0.5" cy="0" r="0.8"><stop offset="0" stop-color="#fff" stop-opacity=".10"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
 <filter id="sh" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="14" stdDeviation="18" flood-color="#000" flood-opacity=".45"/></filter>
</defs>
<g{clip}>
 {sq.replace('/>',' fill="url(#bg)"/>')}
 {sq.replace('/>',' fill="url(#hl)"/>')}
 <g filter="url(#sh)">{body}</g>
</g>
{'' if full else '<rect x="100.5" y="100.5" width="823" height="823" rx="185" fill="none" stroke="#fff" stroke-opacity=".08"/>'}
</svg>'''

def house(p):
    roof = 'M300 478 L512 306 L724 478'
    s = f'''<mask id="cut" maskUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024"><rect width="1024" height="1024" fill="#fff"/><path d="{roof}" fill="none" stroke="#000" stroke-width="82" stroke-linecap="round" stroke-linejoin="round"/></mask>
<g mask="url(#cut)"><path d="M356 462 V676 a34 34 0 0 0 34 34 H634 a34 34 0 0 0 34 -34 V462" fill="none" stroke="url(#gl)" stroke-width="46" stroke-linejoin="round" stroke-linecap="round"/>
<rect x="636" y="318" width="46" height="100" rx="10" fill="url(#gl)"/></g>
<path d="{roof}" fill="none" stroke="url(#gl)" stroke-width="54" stroke-linecap="round" stroke-linejoin="round"/>'''
    for y in (480, 552, 624):
        s += f'<rect x="414" y="{y}" width="196" height="54" rx="13" fill="url(#gl)"/>'
        s += f'<rect x="438" y="{y+22}" width="70" height="10" rx="5" fill="{p["bay"]}" opacity=".55"/>'
        for x in (560, 586):
            s += f'<circle cx="{x}" cy="{y+27}" r="8.5" fill="{p["led"] if x==586 else p["bay"]}"/>'
    return s

def hexa(p):
    cx, cy = 512, 512
    R1, R2, gap = 270, 198, 24
    s = ''
    def pt(r, a): return (cx + r*math.cos(a), cy + r*math.sin(a))
    for i in range(6):
        a0 = math.radians(-90 + 60*i); a1 = a0 + math.radians(60)
        # offset edges inward by gap/2 along the segment boundary normal
        def off(r, a, sign):
            x, y = pt(r, a); n = a + sign*math.pi/2
            return (x + gap/2*math.cos(n), y + gap/2*math.sin(n))
        P = [off(R1,a0,1), off(R1,a1,-1), off(R2,a1,-1), off(R2,a0,1)]
        col = p['seg'][[0,1,2,2,1,0][i]]
        s += '<path d="M' + ' L'.join(f'{x:.1f} {y:.1f}' for x,y in P) + f' Z" fill="{col}" stroke="{col}" stroke-width="18" stroke-linejoin="round"/>'
    hx = ' L'.join(f'{x:.1f} {y:.1f}' for x,y in (pt(132, math.radians(-90+60*i)) for i in range(6)))
    s += f'<path d="M{hx} Z" fill="{p["core"]}" stroke="{p["core"]}" stroke-width="24" stroke-linejoin="round"/>'
    return s

for name, p in PAL.items():
    for g, f in (('maison', house), ('hexagone', hexa)):
        open(f'{g}-{name}.svg','w').write(frame(p, f(p)))
