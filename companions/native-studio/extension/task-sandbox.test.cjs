'use strict';
const test=require('node:test'), assert=require('node:assert/strict');
const {Worker,isMainThread,workerData,parentPort}=require('node:worker_threads');
const core=require('./task-sandbox-core.cjs');
const payload=Buffer.from(require('./task-sandbox-payload.cjs'),'base64');
const {runTask}=require('./task-sandbox.cjs');

if (!isMainThread && workerData==='cancel-running-fixture') {
    // Test-only scheduling fixture: keep evaluating the fixed guest after acknowledging a first result.
    parentPort.once('message',msg=>{
        core.perform(msg);
        parentPort.postMessage('computed');
        for(;;) core.perform(msg);
    });
} else {
    test('guest has no imports and cannot grow its linear memory',()=>{
        const module=new WebAssembly.Module(payload);
        assert.deepEqual(WebAssembly.Module.imports(module),[]);
        assert.deepEqual(WebAssembly.Module.exports(module).map(x=>x.name).sort(),
            ['input_ptr','memory','numeric_stats','paired_scores','result_ptr','text_stats']);
        const ex=new WebAssembly.Instance(module,{}).exports;
        assert.equal(ex.memory.buffer.byteLength,core.limits.guestMemoryBytes);
        assert.throws(()=>ex.memory.grow(1),RangeError);
        assert.equal(ex.text_stats(262145),0);
        assert.equal(ex.paired_scores(0,1),0);
        assert.equal(ex.numeric_stats(7,1),0);
    });
    test('Unicode text, held-out exact labels and quantiles execute in actual worker',async()=>{
        const s='নমস্কার\u3000🌱\r\nCat\u2028';
        assert.deepEqual(await runTask('text-stats',s),{utf8Bytes:Buffer.byteLength(s),characters:[...s].length,words:3,lines:3});
        assert.deepEqual(await runTask('text-stats',''),{utf8Bytes:0,characters:0,words:0,lines:0});
        assert.deepEqual(await runTask('paired-scores',[
            {expected:'a',baseline:'b',candidate:'a'},{expected:'b',baseline:'b',candidate:'a'},
            {expected:'é',baseline:'e\u0301',candidate:'é'},{expected:'c',baseline:'x',candidate:'y'}]),
            {count:4,baselineCorrect:1,candidateCorrect:2,improved:2,regressed:1,baselineAccuracy:.25,candidateAccuracy:.5,accuracyDelta:.25});
        assert.deepEqual(await runTask('numeric-stats',[4,9,1,2]),{count:4,min:1,mean:4,median:3,p95:9,max:9});
        assert.deepEqual(await runTask('numeric-stats',[-Number.MAX_VALUE,Number.MAX_VALUE]),
            {count:2,min:-Number.MAX_VALUE,mean:0,median:0,p95:Number.MAX_VALUE,max:Number.MAX_VALUE});
    });
    test('input sizes, task IDs and data types are bounded before spawning a worker',async()=>{
        for(const [task,input] of [['custom-script','...'],['toString','x'],['text-stats','中'.repeat(87382)],
            ['paired-scores',new Array(8193).fill({})],['paired-scores',[{expected:'\ud800',baseline:'',candidate:''}]],
            ['paired-scores',new Array(44).fill({expected:'x'.repeat(2048),baseline:'x'.repeat(2048),candidate:'x'.repeat(2048)})],
            ['numeric-stats',[1,Infinity]],['numeric-stats',[]],['numeric-stats',new Array(8193).fill(0)]]) {
            await assert.rejects(runTask(task,input));
        }
        const exactly=await runTask('text-stats','a'.repeat(core.limits.maxInputBytes));
        assert.equal(exactly.utf8Bytes,core.limits.maxInputBytes);
        assert.equal((await runTask('numeric-stats',new Array(8192).fill(3))).mean,3);
    });
    test('public runner enforces deadline, concurrent worker cap and releases its slots',async()=>{
        const control=new AbortController();
        const options={signal:control.signal};
        const first=runTask('text-stats','1',options), second=runTask('text-stats','2',options);
        const waiting=Promise.all([assert.rejects(first,{name:'AbortError'}),assert.rejects(second,{name:'AbortError'})]);
        await assert.rejects(runTask('text-stats','3'),/already running/);
        control.abort();
        await waiting;
        await assert.rejects(runTask('text-stats','0',{signal:control.signal}),{name:'AbortError'});
        await assert.rejects(runTask('text-stats','0',{timeoutMs:1}),{name:'TimeoutError'});
        assert.equal((await runTask('text-stats','alive')).words,1);
    });
    test('cancelling after a real guest evaluation terminates the active worker',async()=>{
        let worker;
        const ctl=new AbortController();
        const run=core.runner(()=>{
            worker=new Worker(__filename,{workerData:'cancel-running-fixture'});
            return {listen:(_,fail)=>{worker.once('message',msg=>{assert.equal(msg,'computed');ctl.abort();});worker.once('error',fail);},
                send:(msg,transfer)=>worker.postMessage(msg,transfer),stop:()=>worker.terminate()};
        });
        await assert.rejects(run('text-stats','🌱'.repeat(16000),{signal:ctl.signal}),{name:'AbortError'});
        assert.equal(worker.threadId,-1);
    });
}
