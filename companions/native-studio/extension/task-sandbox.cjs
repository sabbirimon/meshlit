'use strict';
const path=require('node:path');
const {Worker}=require('node:worker_threads');
const {runner,limits}=require('./task-sandbox-core.cjs');
const runTask=runner(()=>{
    const worker=new Worker(path.join(__dirname,'task-sandbox-worker.cjs'),{
        execArgv:[], resourceLimits:{maxOldGenerationSizeMb:24,maxYoungGenerationSizeMb:4,stackSizeMb:2},
    });
    return {
        listen(ok,fail) {
            worker.once('message',ok);
            worker.once('error',fail);
            worker.once('messageerror',fail);
            worker.once('exit',code=>fail(Error('Sandbox worker exited before replying ('+code+')')));
        },
        send:(message,transfer)=>worker.postMessage(message,transfer), stop:()=>worker.terminate(),
    };
});
module.exports={runTask,limits};
