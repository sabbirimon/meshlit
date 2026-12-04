'use strict';
const path = require('node:path');
const os = require('node:os');
const workflow = require('./automaton.cjs');
const {snapshot} = require('./automaton-profile.cjs');
const {runTask} = require('./task-sandbox.cjs');

async function run(vscode, context, request) {
    const {signal, step, infer, route, local, id, draft} = request;
    const config = vscode.workspace.getConfiguration('meshlit.automaton');
    const selectedRoute = config.get('modelRoute', 'localOnly');
    const host = {
        id, route, step, sandbox:runTask,
        status:s => snapshot(config.get('stateDatabase') || path.join(os.homedir(), '.automaton', 'state.db'), s)
    };
    if (local || selectedRoute === 'selected') host.infer = async (messages, s, planner) => {
        s.throwIfAborted();
        if (!local && vscode.workspace.getConfiguration('meshlit.automaton').get('modelRoute', 'localOnly') !== 'selected')
            throw Error('Automaton model sharing was disabled.');
        return infer(messages, s, planner);
    };
    const configCommand = () => vscode.commands.executeCommand('workbench.action.openSettings', 'meshlit.automaton');
    let mode, operation, input, checkpoint;
    const resume = /^resume\s+([0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12})$/i.exec(draft.trim());
    const key = runId => 'meshlit.automaton.checkpoint.v1.' + runId;
    if (resume) {
        const fs = require('node:fs/promises');
        let DatabaseSync;
        try { ({DatabaseSync} = require('node:sqlite')); }
        catch { throw Error('Resuming a checkpoint requires a Studio host with node:sqlite.'); }
        await fs.mkdir(context.globalStorageUri.fsPath,{recursive:true,mode:0o700});
        // SQLite releases the lock if the extension host exits during this local, repeatable calculation.
        const guard = new DatabaseSync(path.join(context.globalStorageUri.fsPath,'automaton-resume.sqlite'));
        try {
            try { guard.exec('BEGIN IMMEDIATE'); } catch { throw Error('A checkpoint is being resumed in another Studio window.'); }
            host.id = resume[1];
            const saved = await context.secrets.get(key(host.id));
            if (!saved) throw Error('This paused run is unavailable or already completed.');
            checkpoint = JSON.parse(saved);
            if (checkpoint.version !== 1 || checkpoint.revision !== workflow.revision || checkpoint.mode !== 'hybrid' ||
                !['numeric-stats','text-stats','paired-scores'].includes(checkpoint.operation)) throw Error('Incompatible Automaton checkpoint.');
            ({mode, operation, input} = checkpoint);
            const prepared = workflow.prepare(mode, operation, input, host);
            const receipt = await workflow.execute(prepared, host, signal);
            await context.secrets.delete(key(host.id));
            return completion(input,receipt);
        } finally { guard.close(); }
    } else {
        const preferred = config.get('defaultMode', 'hybrid');
        const entries = Object.entries(workflow.modes).sort(([a],[b]) => Number(b === preferred) - Number(a === preferred));
        const pick = await vscode.window.showQuickPick([
            ...entries.map(([value, label]) => ({label, value, description:value === preferred ? 'Default' : ''})),
            {label:'Automaton settings…', value:'settings'}
        ], {title:'Automaton · choose a mode for this run'});
        signal.throwIfAborted();
        if (!pick) return;
        if (pick.value === 'settings') { await configCommand(); return; }
        mode = pick.value;
        const available = workflow.choices(mode, host).map(op => ({
            ...op, description:op.needs === 'infer' ? route : 'This device'
        }));
        if (mode === 'original') available.push({id:'source', label:'Save complete original Conway source…', description:workflow.revision.slice(0,8)});
        const choice = await vscode.window.showQuickPick(available, {title:workflow.modes[mode] + ' · choose an operation'});
        signal.throwIfAborted();
        if (!choice) return;
        if (choice.id === 'source') {
            const name = 'automaton-' + workflow.revision.slice(0,8) + '.zip';
            const destination = await vscode.window.showSaveDialog({defaultUri:vscode.Uri.file(path.join(os.homedir(),name)),filters:{'Source archive':['zip']}});
            if (!destination) return;
            const bytes = await vscode.workspace.fs.readFile(vscode.Uri.joinPath(context.extensionUri,'automaton-source.zip'));
            signal.throwIfAborted();
            await vscode.workspace.fs.writeFile(destination,bytes);
            return {request:'Save original Conway source',label:'Original Conway',text:'Saved the complete source archive at revision ' + workflow.revision + '.'};
        }
        operation = choice.id;
        if (operation === 'status') input = '';
        else if (draft.trim()) input = draft;
        else if (operation === 'skill' || operation === 'plan') {
            const picked = await vscode.window.showOpenDialog({canSelectMany:false, canSelectFiles:true,
                canSelectFolders:false, openLabel:choice.label, filters:operation === 'skill' ? {Skills:['md']} : {Plans:['json']}});
            if (!picked?.length) return;
            request.requireFiles();
            const uri = picked[0];
            if (uri.scheme !== 'file') throw Error('Choose a local plan or skill file.');
            const {O_RDONLY,O_NONBLOCK} = require('node:fs').constants;
            const handle = await require('node:fs/promises').open(uri.fsPath,O_RDONLY | O_NONBLOCK);
            try {
                if (!(await handle.stat()).isFile()) throw Error('Choose a regular file.');
                const data = Buffer.alloc(64001);
                let total = 0;
                while (total < data.length) {
                    signal.throwIfAborted();
                    const {bytesRead} = await handle.read(data,total,data.length-total,total);
                    if (!bytesRead) break;
                    total += bytesRead;
                }
                if (total === data.length) throw Error('Automaton input exceeds 64,000 bytes.');
                input = new TextDecoder('utf-8',{fatal:true}).decode(data.subarray(0,total));
            } finally { await handle.close(); }
            request.requireFiles();
        } else input = await vscode.window.showInputBox({title:choice.label,
            prompt:choice.hint, validateInput:text => text.trim() && text.length <= 16000 ? undefined : 'Enter up to 16,000 characters.'});
        if (input === undefined) return;
    }
    signal.throwIfAborted();
    const prepared = workflow.prepare(mode, operation, input, host);
    if (prepared.plan && config.get('reviewPlan', true)) {
        let canPause = operation !== 'explain-stats';
        try { require('node:sqlite'); } catch { canPause = false; }
        const decision = await vscode.window.showQuickPick(canPause ? ['Run now','Save and pause'] : ['Run now'], {
            title:'Conway validated the plan · ' + prepared.plan.tasks.map(t => t.title).join(' → '),
            placeHolder:operation === 'explain-stats' ? 'The calculated statistics go to ' + route : canPause ? 'Pausing saves this input encrypted on this desktop.' : 'Run the calculation on this device.'
        });
        signal.throwIfAborted();
        if (!decision) return;
        if (decision === 'Save and pause') {
            await context.secrets.store(key(host.id), JSON.stringify({version:1, revision:workflow.revision, mode, operation, input}));
            return {request:input, label:'Hybrid · paused', text:'Plan validated. Resume this local run with /automaton resume ' + host.id};
        }
    }
    signal.throwIfAborted();
    const receipt = await workflow.execute(prepared, host, signal);
    return completion(input,receipt);
}
function completion(input,receipt) {
    const {mode,operation}=receipt;
    const content = typeof receipt.result === 'string' ? receipt.result : JSON.stringify(receipt.result,null,2);
    return {request:input || 'Inspect original Automaton state', label:workflow.modes[mode] + ' · ' + operation,
        text:content, steps:receipt.steps, runId:receipt.runId, revision:receipt.conwayRevision};
}
module.exports = {run};
