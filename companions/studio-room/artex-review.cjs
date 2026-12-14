'use strict';
const vscode = require('vscode');
const path = require('node:path');
const {execFile} = require('node:child_process');
const {promisify} = require('node:util');
const crypto = require('node:crypto');
const run = promisify(execFile);

function register(context) {
  let current;
  context.subscriptions.push(vscode.commands.registerCommand('meshlit.artex.review', async (selected) => {
    const files = selected instanceof vscode.Uri ? [selected] : await vscode.window.showOpenDialog({canSelectMany:false, filters:{'ARTEX JSON reports':['json']}, openLabel:'Review findings'});
    if (!files?.length) return;
    if (files[0].scheme !== 'file') { await vscode.window.showErrorMessage('Select a local report.'); return; }
    let report;
    try {
      const result = await run(path.join(context.extensionPath,'studio-room'),['--artex-review',files[0].fsPath],{maxBuffer:12*1024*1024,timeout:10000});
      report = JSON.parse(result.stdout);
    } catch (e) {
      const reason=String(e.stderr||'Unable to open the local report.').trim().slice(0,280);
      await vscode.window.showErrorMessage('ARTEX review: '+reason);
      return;
    }
    current?.dispose();
    const panel = vscode.window.createWebviewPanel('meshlit.artex','ARTEX findings',vscode.ViewColumn.Active,{enableScripts:true,localResourceRoots:[],retainContextWhenHidden:true});
    current=panel;
    panel.onDidDispose(()=>{if(current===panel)current=undefined;});
    panel.webview.onDidReceiveMessage(msg=>{
      if(msg==='ready')void panel.webview.postMessage({report,name:path.basename(files[0].fsPath)});
      if(msg==='copy')void vscode.env.clipboard.writeText(report.overview);
      if(msg==='clear')panel.dispose();
    });
    const nonce=crypto.randomBytes(20).toString('hex');
    panel.webview.html=`<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'nonce-${nonce}'; script-src 'nonce-${nonce}'"><style nonce="${nonce}">
    *{box-sizing:border-box}body{max-width:840px;margin:auto;padding:20px;font:15px/1.5 var(--vscode-font-family);color:var(--vscode-foreground)}header,section,footer{display:flex;gap:10px;align-items:center;flex-wrap:wrap}input,select,button{font:inherit;padding:6px 10px;color:var(--vscode-input-foreground);background:var(--vscode-input-background);border:1px solid var(--vscode-panel-border);border-radius:5px}button,summary{cursor:pointer}details{border-top:1px solid var(--vscode-panel-border);padding:9px 0;overflow-wrap:anywhere}details p{white-space:pre-wrap}h1{margin-bottom:0}footer{margin-top:16px}
    </style></head><body><h1>ARTEX findings</h1><p id="source"></p><p id="overview"></p>
    <header><label>Search <input id="search" type="search"></label><label>Severity <select id="severity"><option>All</option><option>Critical</option><option>High</option><option>Medium</option><option>Low</option><option>Info</option><option>Unknown</option></select></label><button id="copy">Copy counts only</button><button id="clear">Close report</button></header><p id="count" role="status"></p><main></main><footer><button id="prev">Previous</button><button id="next">Next</button></footer>
    <script nonce="${nonce}">
    const api=acquireVsCodeApi(),q=id=>document.getElementById(id);let rows=[],page=0;
    function draw(){const search=q('search').value.trim().toLowerCase(),level=q('severity').value;
      const matches=rows.filter(f=>(level==='All'||f.severity===level)&&[f.title,f.status,f.verification,f.summary].some(s=>s.toLowerCase().includes(search)));
      const main=document.querySelector('main');main.replaceChildren();
      for(const f of matches.slice(page*25,(page+1)*25)){const detail=document.createElement('details'),heading=document.createElement('summary');heading.textContent=f.severity+' · '+f.title;detail.append(heading);
        for(const text of [f.status&&'Reported status: '+f.status,f.verification&&'Reported verification: '+f.verification,f.summary]){if(text){const p=document.createElement('p');p.textContent=text;detail.append(p);}}
        main.append(detail);}
      q('count').textContent=matches.length+' matching findings'+(matches.length?' · page '+(page+1)+' of '+Math.ceil(matches.length/25):'');
      q('next').disabled=(page+1)*25>=matches.length;q('prev').disabled=page===0;
    }
    window.addEventListener('message',({data})=>{rows=data.report.findings;q('source').textContent='Imported from '+data.name;q('overview').textContent=data.report.overview;draw()});
    q('search').oninput=q('severity').onchange=()=>{page=0;draw()};q('prev').onclick=()=>{page--;draw()};q('next').onclick=()=>{page++;draw()};
    q('copy').onclick=()=>api.postMessage('copy');q('clear').onclick=()=>api.postMessage('clear');api.postMessage('ready');
    </script></body></html>`;
  }));
}
module.exports={register};
