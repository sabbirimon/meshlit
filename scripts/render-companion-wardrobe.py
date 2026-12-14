"""Render the original layered wardrobe illustrations with librsvg."""
from pathlib import Path
import subprocess
out=Path(__file__).resolve().parents[1]/"crates/meshlit-desktop/assets"
def render(name, drawing):
    svg=f'<svg xmlns="http://www.w3.org/2000/svg" width="320" height="320" viewBox="0 0 160 160">{drawing}</svg>'
    subprocess.run(['rsvg-convert','-o',out/f'look-{name}.png'],input=svg.encode(),check=True)
palette={
 'stylist':('#c78e77','#693d4e','M58 39Q45 6 78 4Q110 0 108 46L98 57L95 24Q73 34 61 27Z'),
 'fighter':('#bd8161','#363043','M59 32L53 13L62 16L61 4L72 10L78 2L82 8L94 1L93 10L106 6L99 18L105 19L99 32L88 20L80 24L70 20Z'),
 'athlete':('#be845e','#935d34','M58 40Q49 17 64 10Q74 2 92 9Q108 14 104 42L99 57L94 26Q72 29 64 20L62 47Z'),
 'photographer':('#a66b50','#332d44','M58 48Q49 9 75 6Q101 1 104 31Q113 66 104 88L94 75L94 25Q73 34 64 26L63 52Z')}
for name,(skin,hair,fringe) in palette.items():
    render(name,f'''<ellipse cx="80" cy="153" rx="28" ry="4" fill="#2c213c" opacity=".15"/>
    <path fill="{skin}" d="M74 37h12v9q9 1 16 6l9 33q1 7-5 8q-4 1-6-6l-8-22-2 19q8 9 7 19l-5 43q0 6-6 5q-4 0-4-6l-2-34-3 34q-1 7-6 6q-5 0-5-6l-4-42q-1-9 8-20l-3-18-9 22q-2 6-6 5q-6-2-3-9l12-32q6-4 15-6z"/>
    <ellipse cx="80" cy="27" rx="19" ry="20" fill="{skin}"/><path d="{fringe}" fill="{hair}"/>
    <path d="M67 29q4-3 8-1m11 0q4-2 7 1" fill="none" stroke="{hair}" stroke-width="1.7" stroke-linecap="round"/>
    <circle cx="72" cy="32" r="1.5" fill="#312737"/><circle cx="89" cy="32" r="1.5" fill="#312737"/>
    <path d="M76 39q4 3 9-1" fill="none" stroke="#813f49" stroke-width="1.5" stroke-linecap="round"/>''')
pieces={
 'top':'<path fill="#4c828b" d="M66 49l7-3q7 8 15 0l8 4-3 31H68z"/><path d="M69 75l24-4" stroke="#9bd7c8" stroke-width="2"/>',
 'bottom':'<path fill="#423f68" d="M68 80q12 3 24-1l5 18-5 35-10 1-2-25-3 25-10 1-5-35z"/><path d="M66 85h28" stroke="#b5a6d0" stroke-width="2"/>',
 'jacket':'<path fill="#ad5a51" d="M72 46l-9 3-6 8-7 21 10 3 6-16-1 21 9 2 1-36zM87 46l10 3 5 7 8 25-9 3-8-20 2 22-9 1-1-34z"/><path d="M71 48l-3 10 6 6m15-16 4 10-6 7" fill="none" stroke="#ffcc99" stroke-width="1.7"/>',
 'necklace':'<path d="M73 47q6 16 15 0" fill="none" stroke="#edc765" stroke-width="1.5"/><path d="M80 54l3 3-3 4-3-4z" fill="#ffce6f"/>',
 'tattoo':'<path d="M104 84l1-2 1 2 2 1-2 1-1 2-1-2-2-1z" fill="#493a65"/>'}
for name,shape in pieces.items():render(name,shape)
