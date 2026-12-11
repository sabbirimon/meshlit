const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const vm=require('node:vm');
const http=require('node:http');
const sources=require('./model-sources.cjs');

function fixture(base,token=''){
 const state=new Map(),secrets=new Map(),info=[],inputs=[],picks=[];
 let cancelled=false;
 const responses=[base,token];
 const vscode={window:{showInformationMessage:async text=>{info.push(text);return new Promise(()=>{});},
  showInputBox:async options=>{inputs.push(options);return cancelled?undefined:responses.shift();},
  showQuickPick:async items=>{picks.push(items);return items[0];},showWarningMessage:async()=> 'Use connection'}};
 const context={globalState:{get:(k,f)=>state.has(k)?state.get(k):f,update:async(k,v)=>state.set(k,v)},
  secrets:{store:async(k,v)=>secrets.set(k,v),get:async k=>secrets.get(k)}};
 const module={exports:{}};
 vm.runInNewContext(fs.readFileSync(path.join(__dirname,'connections.cjs'),'utf8'),{module,URL,require:n=>n==='vscode'?vscode:require(n)});
 return {...module.exports,context,state,secrets,info,inputs,picks,cancel:()=>{cancelled=true;}};
}
test('Mesh-LLM preset reads a real HTTP catalog, persists source and reuses it for chat',async t=>{
 const received=[];
 const server=http.createServer((req,res)=>{received.push({url:req.url,authorization:req.headers.authorization});res.setHeader('Content-Type','application/json');res.end(JSON.stringify({data:[{id:'fixture-qwen',owned_by:'fixture-node'}]}));});
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 t.after(()=>{server.closeAllConnections();server.close();});
 const base=`http://127.0.0.1:${server.address().port}/v1`,f=fixture(base);
 const profile=await f.addModelSource(f.context,'mesh-llm');
 assert.equal(f.inputs[0].value,'http://127.0.0.1:9337/v1');
 assert.deepEqual(received,[{url:'/v1/models',authorization:undefined}]);
 assert.equal(profile.endpoint,base);assert.equal(profile.model,'fixture-qwen');assert.equal(profile.gateway,true);
 assert.equal(profile.sourceKind,'mesh-llm');assert.equal(sources.category(profile),'Cluster coordinators');
 assert.equal(f.inputs.length,2);assert.match(f.info[0],/not where inference runs/);
 assert.equal(f.state.get('meshlit.connections').length,1);
 const route=await f.chooseConnection(f.context,profile.id);
 assert.equal(route.label,'Mesh-LLM coordinator · fixture-qwen');assert.equal(route.token,'');
 assert.equal(received.length,1); // choosing a route does not send a conversation
});
test('Mesh-LLM setup cancellation and remote unauthenticated HTTP save no profile',async()=>{
 const cancelled=fixture('http://127.0.0.1:9337/v1');cancelled.cancel();
 assert.equal(await cancelled.addModelSource(cancelled.context,'mesh-llm'),undefined);assert.equal(cancelled.state.size,0);
 const unsafe=fixture('http://192.0.2.1:9337/v1');
 await assert.rejects(unsafe.addModelSource(unsafe.context,'mesh-llm'),/HTTPS/);assert.equal(unsafe.state.size,0);
 const noKey=fixture('https://mesh.example/v1');
 await assert.rejects(noKey.addModelSource(noKey.context,'mesh-llm'),/API key/);assert.equal(noKey.state.size,0);
});
test('Mesh-LLM preset is visible on Models and classified as coordinator',()=>{
 const {render}=require('./main-pages.cjs');
 assert.match(render('models'),/data-op="meshLlm"/);
 assert.match(render('models'),/does not verify devices or sharding/);
 assert(sources.clusterKinds.has('mesh-llm'));
});
