"""Adapt a supplied, trusted Puku Live distribution in the staging directory only."""
from pathlib import Path
import json
import os
import plistlib
import shutil
import subprocess
import sys


def replace(path, old, new):
    text = path.read_text(encoding='utf-8')
    if text.count(old) != 1:
        raise ValueError(f'Review Live integration before packaging {path.name}')
    path.write_text(text.replace(old, new), encoding='utf-8')


def embed(app: Path, source: Path):
    mac = sys.platform == 'darwin'
    dest = app / ('Contents/Helpers/MeshLit Live.app' if mac else 'Live')
    if not source.is_absolute() or not source.is_dir():
        raise ValueError('Supply an absolute path to a trusted unpacked Puku Live application')
    if mac:
        subprocess.run(['codesign', '--verify', '--strict', '--deep', source], check=True)
    shutil.copytree(source, dest, symlinks=True)
    for path in dest.rglob('*'):
        if path.is_symlink() and (path.readlink().is_absolute() or not path.resolve().is_relative_to(dest.resolve())):
            raise ValueError('External link in runtime')
    root = dest / ('Contents/Resources/app' if mac else 'resources/app')
    pkg = root / 'package.json'
    meta = json.loads(pkg.read_bytes())
    if meta.get('name') != 'puku-live' or meta.get('main') != 'main.cjs':
        raise ValueError('Unsupported Live package')
    meta.update(name='meshlit-live', productName='MeshLit Live')
    pkg.write_text(json.dumps(meta), encoding='utf-8')
    if mac:
        info = dest / 'Contents/Info.plist'
        data = plistlib.loads(info.read_bytes())
        # Electron locates its helper executables using the original CFBundleName.
        data.update(CFBundleIdentifier='bd.com.imon.meshlit.live',
                    CFBundleDisplayName='MeshLit Live', LSUIElement=True)
        info.write_bytes(plistlib.dumps(data))
    replace(root / 'main.cjs', "minHeight: 520,\n    title: 'Puku Live',", "minHeight: 520,\n    title: 'MeshLit Live',")
    # Route the helper to the engine in this same package, including portable installs.
    replace(root / 'main.cjs', '  backend = spawn(process.execPath,', """  const resources = process.platform === 'darwin'
    ? join(process.resourcesPath, '../../../..', 'Resources')
    : join(process.resourcesPath, '../..')
  env.MESHLIT_SERVER = join(resources, process.platform === 'win32' ? 'llama-server.exe' : 'llama-server')
  env.MESHLIT_MODEL = join(resources, 'qwen2.5-0.5b-instruct-q4_k_m.gguf')
  backend = spawn(process.execPath,""")
    replace(root / 'main.cjs', 'function trusted(e) {', """ipcMain.on('mesh:return', e => {
  if (trusted(e) && !protectedView) main.hide()
})
function trusted(e) {""")
    replace(root / 'preload.cjs', '    onAction:', """    meshReturn: () => ipcRenderer.send('mesh:return'),
    onAction:""")
    page = root / 'index.html'
    replace(page, '<strong>Puku <i>Live</i></strong', '<button id="meshReturn" title="Hide Live and return to MeshLit">← MeshLit</button><strong>Puku <i>Live</i></strong')
    replace(page, 'window.pukuDesktop.onAction(action=>{', """$('meshReturn').onclick=()=>window.pukuDesktop.meshReturn()
      window.pukuDesktop.onAction(action=>{""")
    replace(page, 'const id=action.slice(5)', """const id=action.slice(5)
          if (document.querySelector('dialog[open]')) return state('Close the current panel first.')
          if (['Chat','Plan','Autopilot','Research','Image','Desktop','Game'].includes(id)) {
            if (busy) return state('Finish the current turn before changing modes.')
            $('mode').value=id
            $('mode').onchange()
            $('prompt').focus()
            return
          }
          if (id==='voiceDesk') { $('orb').focus(); return state('Press the voice button to start.') }
          if (['showactivity','bell','float','accessPick'].includes(id)) return $(id).click()""")
    if mac:
        subprocess.run(['codesign','--force','--sign','-',dest], check=True)
    print('Embedded Live', meta['version'])
