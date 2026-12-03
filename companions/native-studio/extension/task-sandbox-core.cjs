(function(root) {
    'use strict';
    const limits=Object.freeze({maxInputBytes:262144, maxItems:8192, maxLabelBytes:2048,
        guestMemoryBytes:327680, maxConcurrent:2, defaultTimeoutMs:10000, maxTimeoutMs:30000});
    const fields=Object.freeze({
        'text-stats':['utf8Bytes','characters','words','lines'],
        'paired-scores':['count','baselineCorrect','candidateCorrect','improved','regressed','baselineAccuracy','candidateAccuracy','accuracyDelta'],
        'numeric-stats':['count','min','mean','median','p95','max'],
    });
    const encoder=new TextEncoder();
    function scalarLabel(text) {
        if(typeof text!=='string' || text.length>limits.maxLabelBytes) throw Error('Each score label must be a string of at most 2048 UTF-8 bytes');
        for(let i=0;i<text.length;i++) {
            const c=text.charCodeAt(i);
            if(c>=0xd800 && c<=0xdbff) {
                const next=text.charCodeAt(++i);
                if(!(next>=0xdc00 && next<=0xdfff)) throw Error('Score labels must contain well-formed Unicode');
            } else if(c>=0xdc00 && c<=0xdfff) throw Error('Score labels must contain well-formed Unicode');
        }
        const bytes=encoder.encode(text);
        if(bytes.length>limits.maxLabelBytes) throw Error('Score label exceeds 2048 UTF-8 bytes');
        return bytes;
    }
    function pack(task,input) {
        if(typeof task!=='string' || !Object.hasOwn(fields,task)) throw Error('Unknown built-in sandbox task');
        if(task==='text-stats') {
            if(typeof input!=='string' || input.length>limits.maxInputBytes) throw Error('Expected up to 256 KiB of UTF-8 text');
            const bounded=new Uint8Array(limits.maxInputBytes);
            const {read,written}=encoder.encodeInto(input,bounded);
            if(read!==input.length) throw Error('Text exceeds 256 KiB of UTF-8');
            return {task,count:0,buffer:bounded.slice(0,written).buffer};
        }
        if(!Array.isArray(input) || !input.length || input.length>limits.maxItems) throw Error('Expected 1 to 8192 items');
        if(task==='numeric-stats') {
            const buffer=new ArrayBuffer(input.length*8), view=new DataView(buffer);
            for(let i=0;i<input.length;i++) {
                if(!Number.isFinite(input[i])) throw Error('Expected finite numeric samples');
                view.setFloat64(i*8,input[i],true);
            }
            return {task,buffer,count:input.length};
        }
        const bounded=new Uint8Array(limits.maxInputBytes), view=new DataView(bounded.buffer);
        let offset=0;
        for(const item of input) {
            if(!item || typeof item!=='object') throw Error('Expected matched expected/baseline/candidate labels');
            const header=offset;
            offset+=6;
            if(offset>bounded.length) throw Error('Packed score rows exceed 256 KiB');
            for(const [i,key] of ['expected','baseline','candidate'].entries()) {
                const bytes=scalarLabel(item[key]);
                if(bytes.length>bounded.length-offset) throw Error('Packed score rows exceed 256 KiB');
                view.setUint16(header+2*i,bytes.length,true);
                bounded.set(bytes,offset); offset+=bytes.length;
            }
        }
        return {task,count:input.length,buffer:bounded.slice(0,offset).buffer};
    }
    // No import object, WASI, clock, random source or host callbacks are provided to the trusted guest.
    let trustedGuest;
    function perform({task,count,buffer}) {
        if(typeof task!=='string' || !Object.hasOwn(fields,task) || !(buffer instanceof ArrayBuffer) || buffer.byteLength>limits.maxInputBytes ||
            !Number.isInteger(count) || count<0 || count>limits.maxItems) throw Error('Invalid sandbox input');
        if(!trustedGuest) {
            const payload=typeof module==='object' && module.exports ? require('./task-sandbox-payload.cjs') : root.MeshlitTaskPayload;
            const compiled=new WebAssembly.Module(Uint8Array.from(atob(payload),c=>c.charCodeAt(0)));
            if(WebAssembly.Module.imports(compiled).length) throw Error('Task guest may not import host functions or memory');
            trustedGuest=compiled;
        }
        const ex=new WebAssembly.Instance(trustedGuest,{}).exports;
        if(ex.memory.buffer.byteLength!==limits.guestMemoryBytes) throw Error('Unexpected guest memory size');
        new Uint8Array(ex.memory.buffer,ex.input_ptr(),buffer.byteLength).set(new Uint8Array(buffer));
        const f={'text-stats':ex.text_stats,'paired-scores':ex.paired_scores,'numeric-stats':ex.numeric_stats}[task];
        if(f(buffer.byteLength,count)!==1) throw Error('Guest rejected malformed or oversized task data');
        const view=new DataView(ex.memory.buffer,ex.result_ptr());
        const response={};
        for(const [i,key] of fields[task].entries()) {
            const n=view.getFloat64(i*8,true);
            if(!Number.isFinite(n)) throw Error('Invalid numeric guest result');
            response[key]=n;
        }
        return response;
    }
    function runner(makeWorker) {
        let active=0;
        return async function runTask(task,input,{signal,timeoutMs=limits.defaultTimeoutMs}={}) {
            if(!Number.isInteger(timeoutMs) || timeoutMs<1 || timeoutMs>limits.maxTimeoutMs) throw Error('Timeout must be 1–30000 milliseconds');
            const abortError=()=>Object.assign(Error('Sandbox task cancelled'),{name:'AbortError'});
            if(signal?.aborted) throw abortError();
            if(active>=limits.maxConcurrent) throw Error('Two sandbox tasks are already running');
            const msg=pack(task,input);
            const worker=makeWorker();
            active++;
            let timer, abort;
            try {
                return await new Promise((resolve,reject)=>{
                    abort=()=>reject(abortError());
                    signal?.addEventListener('abort',abort,{once:true});
                    if(signal?.aborted) {abort();return;}
                    timer=setTimeout(()=>reject(Object.assign(Error('Sandbox task timed out'),{name:'TimeoutError'})),timeoutMs);
                    worker.listen(reply=>{
                        if(reply?.ok===true) resolve(reply.value);
                        else reject(Error(reply?.error||'Sandbox task failed'));
                    }, reject);
                    worker.send(msg,[msg.buffer]);
                });
            } finally {
                clearTimeout(timer);
                if(abort) signal?.removeEventListener('abort',abort);
                try {await worker.stop();} finally {active--;}
            }
        };
    }
    const core=Object.freeze({limits,pack,perform,runner});
    if(typeof module==='object' && module.exports) module.exports=core;
    else root.MeshlitTaskCore=core;
})(globalThis);
