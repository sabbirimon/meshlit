'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const {randomUUID} = require('node:crypto');
const {mkdtemp,rm,readFile} = require('node:fs/promises');
const {tmpdir} = require('node:os');
const path = require('node:path');
const workflow = require('./automaton.cjs');
const {runTask} = require('./task-sandbox.cjs');
const {run} = require('./automaton-chat.cjs');
const {snapshot} = require('./automaton-profile.cjs');
const signal = new AbortController().signal;

test('original parser and validator run independently of a model or wallet', async () => {
    const input = '---\nname: weather\ndescription: Read a forecast\n---\nUse the forecast.';
    const receipt = await workflow.execute(workflow.prepare('original','skill',input),{id:'a'},signal);
    assert.equal(receipt.result.name,'weather');
    assert.equal(receipt.result.instructions,'Use the forecast.');
    const {plan} = workflow.prepare('hybrid','numeric-stats','[1]');
    plan.tasks[0].dependencies=[1];
    await assert.rejects(workflow.execute(workflow.prepare('original','plan',JSON.stringify(plan)),{},signal),/cycle/);
    assert.throws(()=>workflow.prepare('original','ask','hello'),/unavailable/);
});
test('hybrid sends calculated measurements only and records the model destination', async () => {
    let sent, destination='paired test host';
    const host={id:randomUUID(), route:destination, sandbox:runTask, infer:async messages=>{
        sent=messages; return 'The mean is four.';
    }};
    const input=workflow.prepare('hybrid','explain-stats','[2,4,6]',host);
    const receipt=await workflow.execute(input,host,signal);
    assert.equal(receipt.result.measurements.mean,4);
    assert.equal(receipt.result.measurements.count,3);
    assert.match(sent[0].content,/"mean":4/);
    assert.doesNotMatch(sent[0].content,/\[2,4,6\]/);
    assert.ok(receipt.steps.at(-1).includes(destination));
    assert.equal(workflow.choices('hybrid').some(op=>op.id==='explain-stats'),false);
    await assert.rejects(workflow.execute(input,host,AbortSignal.abort()), {name:'AbortError'});
});
test('a paused offline recipe resumes once from its encrypted input on a fresh controller', async t => {
    try { require('node:sqlite'); } catch { return t.skip('Host lacks node:sqlite'); }
    const dir=await mkdtemp(path.join(tmpdir(),'automaton-pause-'));
    t.after(()=>rm(dir,{recursive:true,force:true}));
    const id=randomUUID(), secrets=new Map(), sequence=['hybrid','numeric-stats','Save and pause'];
    const vscode={workspace:{getConfiguration:()=>({get:(_,fallback)=>fallback})},window:{
        showQuickPick:async rows=>{const key=sequence.shift();return rows.find(row=>row===key||row.value===key||row.id===key);},
        showInputBox:async()=>'[2,4,6]'
    }};
    const context={globalStorageUri:{fsPath:dir},secrets:{get:k=>secrets.get(k),store:(k,v)=>secrets.set(k,v),delete:k=>secrets.delete(k)}};
    const options={id,draft:'',signal,local:true,route:'this device'};
    const paused=await run(vscode,context,options);
    assert.ok(paused.text.endsWith(id)); assert.equal(secrets.size,1);
    const attempts=await Promise.allSettled([1,2].map(()=>run(vscode,context,{...options,id:randomUUID(),draft:'resume '+id})));
    assert.equal(attempts.filter(attempt=>attempt.status==='fulfilled').length,1);
    const resumed=attempts.find(attempt=>attempt.status==='fulfilled').value;
    assert.match(attempts.find(attempt=>attempt.status==='rejected').reason.message,/another Studio window|already completed/);
    assert.equal(resumed.runId,id);assert.equal(JSON.parse(resumed.text).mean,4);
    await assert.rejects(run(vscode,context,{...options,draft:'resume '+id}),/unavailable or already completed/);
});
test('original SQL snapshot reads only status fields and leaves profile bytes intact', async t=>{
    let DatabaseSync;
    try { ({DatabaseSync}=require('node:sqlite')); } catch { return t.skip('Host lacks node:sqlite'); }
    const dir=await mkdtemp(path.join(tmpdir(),'conway-state-'));
    try {
        const file=path.join(dir,'state.db');
        await assert.rejects(snapshot(file,signal),/unavailable/);
        const db=new DatabaseSync(file);
        db.exec("CREATE TABLE kv(key,value); INSERT INTO kv VALUES('agent_state','sleeping'); CREATE TABLE schema_version(version); INSERT INTO schema_version VALUES(1); CREATE TABLE turns(thinking); INSERT INTO turns VALUES('private memory'); CREATE TABLE skills(enabled); CREATE TABLE heartbeat_entries(enabled); CREATE TABLE children(id)");
        db.close();
        const before=await readFile(file);
        const state=await snapshot(file,signal);
        assert.equal(state.state,'sleeping');assert.equal(state.turns,1);
        assert.ok(!JSON.stringify(state).includes('private memory'));
        assert.deepEqual(await readFile(file),before);
    } finally {await rm(dir,{recursive:true,force:true});}
});
