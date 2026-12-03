(function(root) {
    'use strict';
    // Capture the packaged script location when the classic script is loaded.
    const url=new URL('task-sandbox-worker.js',document.currentScript.src).href;
    const core=root.MeshlitTaskCore;
    const runTask=core.runner(()=>{
        const worker=new Worker(url);
        return {
            listen(ok,fail) {
                worker.onmessage=e=>ok(e.data);
                worker.onerror=e=>fail(Error(e.message||'Sandbox worker failed'));
                worker.onmessageerror=()=>fail(Error('Sandbox worker returned invalid data'));
            },
            send:(message,transfer)=>worker.postMessage(message,transfer), stop:()=>worker.terminate(),
        };
    });
    root.MeshlitTaskSandbox=Object.freeze({runTask,limits:core.limits});
})(globalThis);
