'use strict';
const fs=require('node:fs');
const path=require('node:path');
const crypto=require('node:crypto');
const types={Pages:['md','txt','pdf','doc','docx','rtf','html'],Slides:['ppt','pptx','key','odp'],Sheets:['csv','tsv','xlsx','xls','numbers','ods'],Images:['png','jpg','jpeg','gif','webp','svg','avif','heic']};
function category(file){
    const ext=path.extname(file).slice(1).toLowerCase();
    return Object.keys(types).find(type=>types[type].includes(ext))||'Other';
}
class Library {
    constructor(directory){
        fs.mkdirSync(directory,{recursive:true});
        this.db=new (require('node:sqlite').DatabaseSync)(path.join(directory,'file-library.sqlite'));
        this.db.exec('PRAGMA busy_timeout=3000; PRAGMA foreign_keys=ON; CREATE TABLE IF NOT EXISTS spaces(id TEXT PRIMARY KEY,name TEXT NOT NULL UNIQUE COLLATE NOCASE); CREATE TABLE IF NOT EXISTS items(id TEXT PRIMARY KEY,file TEXT UNIQUE NOT NULL,received INTEGER NOT NULL,space TEXT REFERENCES spaces(id),trashed INTEGER NOT NULL DEFAULT 0,updated INTEGER NOT NULL);');
    }
    add(file,received=false,space=null){
        if(!path.isAbsolute(file))throw Error('Choose a local file.');
        this.db.prepare('INSERT INTO items(id,file,received,space,updated) VALUES(?,?,?,?,?) ON CONFLICT(file) DO UPDATE SET trashed=0,updated=excluded.updated,received=excluded.received,space=COALESCE(excluded.space,items.space)').run(crypto.randomUUID(),file,+received,space,Date.now());
    }
    snapshot(){
        return {spaces:this.db.prepare('SELECT id,name FROM spaces ORDER BY name COLLATE NOCASE').all(),
            items:this.db.prepare('SELECT * FROM items ORDER BY updated DESC,id').all().map(({file,...item})=>({...item,name:path.basename(file),type:category(file),ext:path.extname(file).slice(1,9).toUpperCase()}))};
    }
    create(name){
        name=name.trim();if(!name||name.length>80)throw Error('Use a space name of 1 to 80 characters.');
        if(this.db.prepare('SELECT id FROM spaces WHERE name=? COLLATE NOCASE').get(name))throw Error('A space already has that name.');
        const id=crypto.randomUUID();this.db.prepare('INSERT INTO spaces VALUES(?,?)').run(id,name);return id;
    }
    trash(id,value){this.db.prepare('UPDATE items SET trashed=?,updated=? WHERE id=?').run(+value,Date.now(),id);}
    move(id,space){this.db.prepare('UPDATE items SET space=?,updated=? WHERE id=? AND trashed=0').run(space,Date.now(),id);}
    close(){this.db.close();}
}
function register(vscode,context,chat){
    const db=new Library(context.globalStorageUri.fsPath);let panel;
    function refresh(view){return panel?.webview.postMessage({op:'state',...db.snapshot(),view});}
    async function act(m){
        if(!m || typeof m.op!=='string')return;
        if(m.op==='ready')return refresh();
        if(m.op==='chat')return chat();
        if(m.op==='add'){
            const files=await vscode.window.showOpenDialog({canSelectMany:true,canSelectFiles:true,canSelectFolders:false,openLabel:m.received?'Add received files':'Add to Library'});
            for(const uri of files||[])if(uri.scheme==='file')db.add(uri.fsPath,!!m.received,m.space||null);
        }else if(m.op==='create'){
            const name=await vscode.window.showInputBox({title:'New space',placeHolder:'Space name'});if(!name)return;
            return refresh(db.create(name));
        }else if(typeof m.id==='string'){
            const item=db.db.prepare('SELECT * FROM items WHERE id=?').get(m.id);if(!item)return refresh();
            if(m.op==='trash'||m.op==='restore')db.trash(m.id,m.op==='trash');
            if(m.op==='move'&&!item.trashed){
                const choices=[{label:'Outside a space',id:null},...db.snapshot().spaces.map(s=>({label:s.name,id:s.id}))];
                const choice=await vscode.window.showQuickPick(choices,{title:'Move library item to space'});if(choice)db.move(m.id,choice.id);
            }
            if(m.op==='open'&&!item.trashed){
                if(!(await fs.promises.stat(item.file).catch(()=>null))?.isFile())throw Error('This file has moved or is unavailable.');
                await vscode.commands.executeCommand('vscode.open',vscode.Uri.file(item.file));
                db.db.prepare('UPDATE items SET updated=? WHERE id=?').run(Date.now(),m.id);
            }
        }
        return refresh();
    }
    function show(){
        if(panel){panel.reveal();refresh();return;}
        panel=vscode.window.createWebviewPanel('meshlit.library','Meshlit · Library',vscode.ViewColumn.Active,{enableScripts:true,retainContextWhenHidden:true,localResourceRoots:[]});
        panel.webview.onDidReceiveMessage(m=>act(m).catch(e=>vscode.window.showErrorMessage(e.message)));
        panel.onDidChangeViewState(()=>{if(panel?.active)refresh();});
        panel.onDidDispose(()=>{panel=undefined;});
        panel.webview.html=require('./studio-library-view.cjs').page(crypto.randomBytes(20).toString('hex'));
    }
    context.subscriptions.push({dispose:()=>{panel?.dispose();db.close();}});
    return {show,record(uri){if(uri?.scheme==='file'){db.add(uri.fsPath);refresh();}}};
}
module.exports={Library,category,register};
