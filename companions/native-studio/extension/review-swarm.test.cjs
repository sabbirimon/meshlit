const test=require('node:test'),assert=require('node:assert/strict');
const {review,inspectAnswer,sources}=require('./review-swarm.cjs');
const text='Downloads must work offline.\nA failed download shows a retry button.';
const config=()=>({text,signal:new AbortController().signal,notify(){},controls:new Map(),concurrency:3});
test('independent contexts overlap and only source-linked notes reach the coordinator',async()=>{
    let running=0,peak=0,coordinator=0;
    const opts=config(), phases=[];
    const result=await review({...opts,notify:(id,_,state)=>phases.push(id+'/'+state),infer:async(messages,_signal,grammar)=>{
        if(!grammar){coordinator++;assert.match(messages[1].content,/failed download/);assert.doesNotMatch(messages[1].content,/fabricated/);return 'Combined findings.';}
        running++;peak=Math.max(peak,running);
        await new Promise(r=>setTimeout(r,10));running--;
        assert.equal(messages.length,2);
        return messages[0].content.includes('Ambiguity reviewer')?'{"line":9,"finding":"fabricated"}':'{"line":2,"finding":"Check retry."}';
    }});
    assert.equal(peak,3);assert.equal(coordinator,1);assert.equal(result.linked,2);assert.equal(opts.controls.size,0);
    assert.ok(phases.includes('ambiguity/Unlinked'));assert.match(result.text,/L2\nCheck retry/);
});
test('a queued worker can be stopped and one failed worker does not discard another result',async()=>{
    const opts=config();let calls=0,firstRelease;
    const running=review({...opts,concurrency:1,infer:async(_m,_s,grammar)=>{
        if(!grammar)throw Error('coordinator unavailable');
        if(++calls===1){await new Promise(r=>{firstRelease=r});return '{"line":1,"finding":"Check offline."}';}
        throw Error('worker unavailable');
    }});
    opts.controls.get('ambiguity')();firstRelease();const result=await running;
    assert.equal(result.linked,1);assert.equal(calls,2);assert.match(result.text,/Ambiguity reviewer · Stopped/);
    assert.match(result.text,/Acceptance reviewer · Failed/);assert.match(result.text,/coordinator could not finish/);
});
test('whole-run cancellation stops all in-flight workers and never dispatches a coordinator',async()=>{
    const opts=config(),ctrl=new AbortController();let calls=0;
    const pending=review({...opts,signal:ctrl.signal,infer:(_m,signal)=>{calls++;return new Promise((_,reject)=>signal.addEventListener('abort',()=>reject(signal.reason),{once:true}));}});
    ctrl.abort();await assert.rejects(pending,{name:'AbortError'});assert.equal(calls,3);assert.equal(opts.controls.size,0);
});
test('review anchors are drawn from the original text and input is bounded',()=>{
    assert.equal(inspectAnswer('null',sources(text)).state,'Unlinked');
    assert.equal(inspectAnswer('{"line":1,"finding":"A","quote":"invented"}',sources(text)).quote,'Downloads must work offline.');
    assert.throws(()=>sources('x'.repeat(5001)));
});
test('stopping an active reviewer keeps other workers and their synthesis running',async()=>{
    const opts=config();
    const run=review({...opts,infer:async(messages,signal,grammar)=>{
        if(!grammar)return 'Two reviews finished.';
        if(messages[0].content.includes('Ambiguity reviewer')){
            await new Promise((_,reject)=>signal.addEventListener('abort',()=>reject(signal.reason),{once:true}));
        }
        return '{"line":1,"finding":"Check offline access."}';
    }});
    opts.controls.get('ambiguity')();
    const result=await run;
    assert.equal(result.linked,2);
    assert.match(result.text,/Ambiguity reviewer · Stopped/);
    assert.match(result.text,/Two reviews finished/);
    assert.equal(opts.controls.size,0);
});
