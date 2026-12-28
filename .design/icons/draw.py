# Draws the icon options of the second round. Usage: python3 -I .design/icons/draw.py
from math import cos, sin, radians
from pathlib import Path

here = Path(__file__).parent
grads = [
    ("Base", "#232b3b", "#0b0e14"), ("Edge", "#5a6680", "#1a2130"), ("Gold", "#ffd37a", "#e0a234"),
    ("Blue", "#94ccff", "#55a3f0"), ("Green", "#9be87f", "#69c44c"), ("Red", "#ff8d95", "#e65a67"),
]
head = (
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">\n<defs>\n'
    + "".join(
        f'<linearGradient id="@{n}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{a}"/>'
        f'<stop offset="1" stop-color="{b}"/></linearGradient>\n' for n, a, b in grads)
    + '</defs>\n<rect x="100" y="100" width="824" height="824" rx="186" fill="url(#@Edge)"/>\n'
    + '<rect x="105" y="105" width="814" height="814" rx="181" fill="url(#@Base)"/>\n'
)


def arc(r, a, b, cx=512, cy=512):
    p = lambda t: f"{cx + r * cos(radians(t)):.1f} {cy + r * sin(radians(t)):.1f}"
    return f"M{p(a)}A{r} {r} 0 {int(abs(b - a) > 180)} {int(b > a)} {p(b)}"


art = {}
art["floppy"] = '''<path d="M298 212H676C698 212 716 220 731 235L789 293C804 308 812 326 812 348V726A86 86 0 0 1 726 812H298A86 86 0 0 1 212 726V298A86 86 0 0 1 298 212Z" fill="url(#@Gold)"/>
<path d="M336 212H644V374A34 34 0 0 1 610 408H370A34 34 0 0 1 336 374Z" fill="#1a1200"/>
<rect x="528" y="248" width="66" height="124" rx="26" fill="url(#@Gold)"/>
<path d="M292 812V534A48 48 0 0 1 340 486H684A48 48 0 0 1 732 534V812Z" fill="#fff0cc"/>
<rect x="344" y="538" width="336" height="58" rx="29" fill="url(#@Blue)"/>
<rect x="344" y="622" width="336" height="58" rx="29" fill="url(#@Green)"/>
<rect x="344" y="706" width="206" height="58" rx="29" fill="url(#@Red)"/>
'''
bands = [(-90, "Blue"), (30, "Green"), (150, "Red")]
art["lifebuoy"] = (
    "".join(f'<path d="{arc(322, m + 24, m + 96)}" fill="none" stroke="#fff0cc" stroke-width="22" stroke-linecap="round"/>\n' for m, _ in bands)
    + '<circle cx="512" cy="512" r="212" fill="none" stroke="url(#@Gold)" stroke-width="168"/>\n'
    + "".join(f'<path d="{arc(212, m - 23, m + 23)}" fill="none" stroke="url(#@{c})" stroke-width="184"/>\n' for m, c in bands)
)
art["parachute"] = '''<path d="M250 480L452 684M424 480L484 684M600 480L540 684M774 480L572 684" fill="none" stroke="#fff0cc" stroke-width="18" stroke-linecap="round"/>
<path d="M212 476C212 306 346 190 512 190S812 306 812 476C812 502 784 508 768 488C738 452 662 452 634 488C622 504 606 504 594 488C566 452 458 452 430 488C418 504 402 504 390 488C362 452 286 452 256 488C240 508 212 502 212 476Z" fill="url(#@Gold)"/>
<path d="M410 478C410 350 446 250 512 190C578 250 614 350 614 478" fill="none" stroke="#1a1200" stroke-opacity=".55" stroke-width="20" stroke-linecap="round"/>
<rect x="356" y="646" width="148" height="98" rx="30" fill="url(#@Blue)"/>
<rect x="520" y="646" width="148" height="98" rx="30" fill="url(#@Green)"/>
<rect x="438" y="760" width="148" height="98" rx="30" fill="url(#@Red)"/>
'''
art["piggy"] = '''<circle cx="372" cy="262" r="58" fill="url(#@Blue)"/>
<circle cx="496" cy="222" r="58" fill="url(#@Green)"/>
<circle cx="620" cy="262" r="58" fill="url(#@Red)"/>
<path d="M262 566C214 566 198 528 206 494" fill="none" stroke="#e0a234" stroke-width="32" stroke-linecap="round"/>
<rect x="328" y="708" width="104" height="124" rx="40" fill="#c98d2c"/>
<rect x="582" y="708" width="104" height="124" rx="40" fill="#c98d2c"/>
<path d="M610 420L716 344C734 332 754 342 754 364V500Z" fill="url(#@Gold)" stroke="#e8ad43" stroke-width="20" stroke-linejoin="round"/>
<ellipse cx="506" cy="584" rx="272" ry="204" fill="url(#@Gold)"/>
<rect x="706" y="522" width="128" height="140" rx="52" fill="#fff0cc"/>
<path d="M758 572V612M792 572V612" stroke="#1a1200" stroke-width="22" stroke-linecap="round"/>
<circle cx="668" cy="528" r="26" fill="#1a1200"/>
<path d="M408 446H584" stroke="#1a1200" stroke-width="36" stroke-linecap="round"/>
'''
leaf = "M0 0C-74 -44 -78 -136 0 -196C78 -136 74 -44 0 0Z"
art["acorn"] = (
    "".join(f'<path d="{leaf}" transform="translate(512 356) rotate({r})" fill="url(#@{c})"/>\n' for r, c in [(-58, "Blue"), (58, "Red"), (0, "Green")])
    + '''<path d="M286 540H738C738 676 650 760 548 826C524 842 500 842 476 826C374 760 286 676 286 540Z" fill="url(#@Gold)"/>
<path d="M232 512C232 402 356 330 512 330S792 402 792 512C792 552 768 574 730 574H294C256 574 232 552 232 512Z" fill="#fff0cc"/>
<path d="M348 498L396 446M464 498L512 446M580 498L628 446" stroke="#1a1200" stroke-opacity=".6" stroke-width="28" stroke-linecap="round"/>
''')
art["rewind"] = f'''<path d="{arc(258, -128, 168)}" fill="none" stroke="url(#@Gold)" stroke-width="104" stroke-linecap="round"/>
<path d="M244 392L282 226L420 396Z" fill="url(#@Gold)" stroke="#f8c86a" stroke-width="36" stroke-linejoin="round"/>
<rect x="398" y="426" width="104" height="104" rx="34" fill="url(#@Blue)"/>
<rect x="522" y="426" width="104" height="104" rx="34" fill="url(#@Green)"/>
<rect x="460" y="550" width="104" height="104" rx="34" fill="url(#@Red)"/>
'''
for i, (name, body) in enumerate(art.items(), 4):
    (here / f"{i}-{name}.svg").write_text((head + body + "</svg>\n").replace("@", name[:2]))
