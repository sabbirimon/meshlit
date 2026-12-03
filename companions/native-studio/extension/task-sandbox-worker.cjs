(function(root) {
    'use strict';
    let core, receive, send;
    if(typeof module==='object' && module.exports) {
        const {parentPort}=require('node:worker_threads');
        core=require('./task-sandbox-core.cjs');
        receive=fn=>parentPort.once('message',fn); send=msg=>parentPort.postMessage(msg);
    } else {
        importScripts('task-sandbox-core.js','task-sandbox-payload.js');
        core=root.MeshlitTaskCore;
        receive=fn=>root.addEventListener('message', e=>fn(e.data), {once:true});
        send=msg=>root.postMessage(msg);
    }
    receive(message=>{
        try {
            const value=core.perform(message);
            send({ok:true,value});
        } catch(e) {send({ok:false,error:e.message});}
    });
})(globalThis);
