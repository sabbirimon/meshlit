'use strict';
const element=id=>document.getElementById(id);
const hints={
    'text-stats':'Enter the text you want to count.',
    'numeric-stats':'Enter numbers as a JSON array, for example [3, 5, 7].',
    'paired-scores':'Enter one row per held-out item, for example [{"expected":"A","baseline":"B","candidate":"A"}].'
};
element('task').onchange=()=>{element('hint').textContent=hints[element('task').value];};
let active;
element('run').onclick=async()=>{
    if(active)return;
    active=new AbortController();
    element('run').disabled=true;
    element('cancel').disabled=false;
    element('result').textContent='Running…';
    try {
        const id=element('task').value, text=element('data').value;
        if(text.length>262144)throw Error('Input exceeds 262,144 characters.');
        const value=id==='text-stats'?text:JSON.parse(text);
        const result=await MeshlitTaskSandbox.runTask(id,value,{signal:active.signal});
        element('result').textContent=JSON.stringify(result,null,2);
    } catch(error){element('result').textContent=error.message;}
    finally {active=undefined;element('run').disabled=false;element('cancel').disabled=true;}
};
element('cancel').onclick=()=>active?.abort();
