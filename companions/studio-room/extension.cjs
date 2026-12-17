'use strict';
const vscode = require('vscode');
const {spawn} = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const readline = require('node:readline');
const crypto = require('node:crypto');
const categories = ['web','device','agent'];
const modes = ['Ask','Auto','Off'];
const commands = {devices:'meshlit.studio.pair',control:'meshlit.studio.control',settings:'meshlit.studio.settings'};
function activate(context) {
  require('./artex-review.cjs').register(context);
  let panel;
  const readModes = () => Object.fromEntries(categories.map(k=>[k,context.workspaceState.get('room.'+k,'Ask')]));
  context.subscriptions.push(vscode.window.registerTreeDataProvider('meshlit.companion.start',{getChildren:()=>[],getTreeItem:x=>x}));
  context.subscriptions.push(vscode.commands.registerCommand('meshlit.companion.open',()=>{
    if(panel){panel.reveal();return;}
    const root=context.extensionUri;
    panel=vscode.window.createWebviewPanel('meshlit.companion.room','Companion room',vscode.ViewColumn.Active,
      {enableScripts:true,retainContextWhenHidden:true,localResourceRoots:[root]});
    const view=panel.webview;
    const post=data=>view.postMessage(data);
    const folder=context.extensionPath;
    const bridge=path.join(folder,'studio-room');
    const child=spawn(bridge,[],{stdio:['pipe','pipe','ignore']});
    let busy=false, closed=false, confidential=false, idle;
    const endPrivate=()=>{
      if(confidential&&!closed)panel.dispose();
    };
    const touch=()=>{
      clearTimeout(idle);
      if(confidential)idle=setTimeout(endPrivate,120000);
    };
    panel.onDidChangeViewState(e=>{if(!e.webviewPanel.active)endPrivate();});
    const focus=vscode.window.onDidChangeWindowState(e=>{if(!e.focused)endPrivate();});
    const controller=new AbortController();
    const fail=message=>{busy=false;void post({error:message});};
    child.on('error',()=>fail('The native room could not start. Install the Intel Mac Studio add-on on a supported Mac.'));
    child.stdin.on('error',()=>{if(!closed)fail('Reopen the companion room to reconnect.');});
    child.on('exit',()=>{if(!closed)fail('The companion host closed. Reopen the room.');});
    readline.createInterface({input:child.stdout}).on('line',line=>{
      if(closed)return;
      busy=false;try{
        const data=JSON.parse(line);
        if(confidential && data.error){endPrivate();return;}
        confidential=!!data.private;
        touch();
        void post({...data,modes:readModes()});
      }catch{fail('Invalid companion response.');}
    });
    const nonce=crypto.randomBytes(18).toString('hex');
    const asset=view.asWebviewUri(vscode.Uri.joinPath(root,'assets')).toString();
    view.html=fs.readFileSync(path.join(folder,'panel.html'),'utf8').replaceAll('{{nonce}}',nonce).replaceAll('{{csp}}',view.cspSource).replaceAll('{{assets}}',asset);
    async function approve(group){
      if(group==='web' && context.globalState.get('chat-permissions',{}).internet===false)throw Error('Internet search is disabled in Studio Permissions.');
      if(group!=='web'&&!vscode.workspace.isTrusted)throw Error('Trust this workspace to use device or agent controls.');
      const mode=readModes()[group];
      if(mode==='Off')throw Error('This action is off under Permissions.');
      if(mode==='Auto')return true;
      const detail={web:'Send this search to English Wikipedia.',agent:'Send the typed task to the named model already approved in Studio.',device:'Open the paired-device or local app control in Studio.'}[group];
      const choice=await vscode.window.showInformationMessage(detail,'Allow once','Remember for workspace');
      if(choice==='Remember for workspace')await context.workspaceState.update('room.'+group,'Auto');
      return !!choice;
    }
    view.onDidReceiveMessage(async msg=>{
      if(msg?.op==='clearPrivate'){endPrivate();return;}
      if(busy || closed || !msg || typeof msg.op!=='string')return;
      busy=true;
      try{
        if(msg.op==='mature'&&msg.enabled)confidential=true;
        if(confidential && !['mature','state','start','end','send'].includes(msg.op))throw Error('End private chat to use other controls.');
        touch();
        if(msg.op==='access'){
          if(!categories.includes(msg.group)||!modes.includes(msg.value))throw Error('Unknown permission.');
          await context.workspaceState.update('room.'+msg.group,msg.value);
          busy=false;await post({modes:readModes(),notice:'Permission saved.'});return;
        }
        if(!confidential && msg.op==='send' && typeof msg.text==='string'){
          if(msg.text.trim().toLowerCase()==='/artex'){await vscode.commands.executeCommand('meshlit.artex.review');busy=false;await post({notice:'ARTEX file selection closed.'});return;}
          const match=msg.text.trim().match(/^\/(web|agent|devices|control|settings)(?:\s+([\s\S]+))?$/i);
          if(match){
            const name=match[1].toLowerCase(), arg=(match[2]||'').trim();
            const group={web:'web',agent:'agent',devices:'device',control:'device'}[name];
            if((name==='web'||name==='agent')&&(!arg||arg.length>4000))throw Error('Include a request after the command (up to 4,000 characters).');
            let result='Cancelled.';
            if(!group || await approve(group)){
              if(name==='web'){
                const url=new URL('https://en.wikipedia.org/w/api.php');
                url.search=new URLSearchParams({action:'query',list:'search',srsearch:arg,srlimit:'4',format:'json'}).toString();
                const response=await fetch(url,{signal:AbortSignal.any([controller.signal,AbortSignal.timeout(15000)]),headers:{'User-Agent':'MeshLit-Studio/1.0 (https://imon.com.bd/meshlit/)'}});
                if(!response.ok)throw Error('Wikipedia returned '+response.status);
                const rows=(await response.json()).query.search;
                result=rows.map(r=>r.title+' — https://en.wikipedia.org/?curid='+r.pageid).join('\n')||'No matching articles.';
              }else{
                const command=name==='agent'?'meshlit.studio.delegateTask':commands[name];
                if(!(await vscode.commands.getCommands(true)).includes(command))throw Error('Install or enable the MeshLit Studio workbench for this action.');
                const reply=await vscode.commands.executeCommand(command,...(name==='agent'?[arg]:[]));
                result=name==='agent'?(typeof reply==='string'?reply:reply?.text||'Task submitted to Studio.'): 'Opened '+name+' in Studio.';
              }
            }
            busy=false;await post({notice:result,modes:readModes()});return;
          }
        }
        if(child.exitCode!==null || child.stdin.destroyed)throw Error('Reopen the companion room to restart the host.');
        child.stdin.write(JSON.stringify(msg)+'\n');
      }catch(e){fail(e.message);}
    });
    panel.onDidDispose(()=>{closed=true;focus.dispose();clearTimeout(idle);controller.abort();child.stdin.end();panel=undefined;});
  }));
}
module.exports={activate};
