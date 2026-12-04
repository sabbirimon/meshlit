'use strict';
const fs=require('node:fs');
const path=require('node:path');
const os=require('node:os');
const exec=require('node:util').promisify(require('node:child_process').execFile);
const macApps={'Safari':'safari','Google Chrome':'chromium','Google Chrome Beta':'chromium','Google Chrome Dev':'chromium','Microsoft Edge':'chromium','Brave Browser':'chromium','Firefox':'open'};
function httpUrl(value){
    const u=new URL(value.trim());
    if(!['http:','https:'].includes(u.protocol)||u.username||u.password)throw Error('Enter an HTTP or HTTPS address without embedded credentials.');
    return u.href;
}
function installed(){
    if(process.platform!=='darwin')return [];
    return Object.entries(macApps).flatMap(([label,kind])=>{
        const app=['/Applications',path.join(os.homedir(),'Applications'),'/System/Applications'].map(dir=>path.join(dir,label+'.app')).find(p=>fs.existsSync(p));
        return app?[{label,kind,app}]:[];
    });
}
async function choose(vscode,context,draft=''){
    const choices=[{label:'Meshlit browser',kind:'studio'},...installed(),{label:'System default browser',kind:'default'}];
    const last=context.globalState.get('chat-browser-choice');
    const pick=await vscode.window.showQuickPick(choices.sort((a,b)=>Number(b.label===last)-Number(a.label===last)),{title:'Use browser · choose where to browse'});
    if(!pick)return;
    const actions=['Open page'];
    if(['safari','chromium'].includes(pick.kind))actions.push('Navigate active tab','Reload active tab');
    if(pick.kind==='chromium')actions.push('Back in active tab','Forward in active tab');
    const op=actions.length===1?actions[0]:await vscode.window.showQuickPick(actions,{title:pick.label+' · browser action'});
    if(!op)return;
    let url;
    if(op==='Open page'||op==='Navigate active tab'){
        let initial='';try{initial=httpUrl(draft);}catch{}
        const input=await vscode.window.showInputBox({title:pick.label+' · '+op,value:initial,placeHolder:'https://example.com',validateInput:v=>{try{httpUrl(v);}catch{return 'Enter a full HTTP or HTTPS address.'}}});
        if(!input)return;
        url=httpUrl(input);
    }
    if(pick.kind==='studio'){
        const cmds=await vscode.commands.getCommands(true);
        if(!cmds.includes('workbench.action.browser.open'))throw Error('This editor version does not include the Studio browser.');
        await vscode.commands.executeCommand('workbench.action.browser.open',{url,openToSide:true});
    }else if(pick.kind==='default'){
        if(!await vscode.env.openExternal(vscode.Uri.parse(url)))throw Error('The default browser could not open the page.');
    }else if(op==='Open page')await exec('/usr/bin/open',['-a',pick.app,url]);
    else{
        // Browser names and AppleScript verbs come exclusively from the fixed catalog above.
        const tab=pick.kind==='safari'?'current tab of front window':'active tab of front window';
        const cmd={'Navigate active tab':'set URL of '+tab+' to item 1 of argv','Reload active tab':pick.kind==='safari'?'set URL of '+tab+' to URL of '+tab:'reload '+tab,
            'Back in active tab':'go back '+tab,'Forward in active tab':'go forward '+tab}[op];
        const script='on run argv\ntell application "'+pick.label+'"\nif (count of windows) is 0 then error "Open a browser window first."\n'+cmd+'\nreturn ""\nend tell\nend run';
        try{await exec('/usr/bin/osascript',['-e',script,...(url?[url]:[])],{timeout:30000});}
        catch(e){if(String(e.stderr).includes('-1743'))throw Error('macOS denied browser control. Allow Meshlit in Privacy & Security → Automation, or choose Open page.');throw Error('The browser could not perform this action. Check that its window is open and macOS allows Automation.');}
    }
    await context.globalState.update('chat-browser-choice',pick.label);
}
module.exports={choose,httpUrl,installed};
