const test=require('node:test'),assert=require('node:assert/strict');
const {documentFor,exportProfile}=require('./suparagent-profile.cjs');
const bot={name:'Research helper',instructions:'Explain the evidence clearly.\nKeep references.'};
test('portable agent contains only name and instructions, never inherited access or provider data',()=>{
 const result=documentFor({...bot,modelId:'secret-route',endpoint:'https://example.test',token:'secret',workspace:'/private',approvalMode:'unrestricted',notes:'private',skills:['run']});
 assert.deepEqual(result,{format:'suparagent.agent',version:1,agent:bot});
 assert.equal(Object.keys(result.agent).length,2);
 for(const value of [null,{...bot,name:'a\nb'},{...bot,name:'x'.repeat(61)},{...bot,instructions:'x'.repeat(2001)},{...bot,instructions:'\0'},{...bot,instructions:' '}])assert.throws(()=>documentFor(value));
});
test('export cancellation, stale profile and remote destination cannot write or notify success',async()=>{
 let writes=0,notes=0,uri;
 const api={window:{showSaveDialog:async()=>uri,showInformationMessage:async()=>notes++},workspace:{fs:{writeFile:async()=>writes++}}};
 assert.equal(await exportProfile(api,bot),false);
 uri={scheme:'file'};assert.equal(await exportProfile(api,bot,()=>false),false);
 uri={scheme:'vscode-remote'};await assert.rejects(exportProfile(api,bot),/local file/);
 assert.equal(writes,0);assert.equal(notes,0);
});
test('saved file is importable JSON and write failure never claims success',async()=>{
 let body,notes=0,fail=false;
 const uri={scheme:'file'},api={window:{showSaveDialog:async()=>uri,showInformationMessage:async()=>notes++},workspace:{fs:{writeFile:async(destination,data)=>{assert.equal(destination,uri);if(fail)throw Error('write failed');body=data;}}}};
 assert.equal(await exportProfile(api,bot),true);assert.deepEqual(JSON.parse(body.toString()),documentFor(bot));assert.equal(notes,1);
 fail=true;await assert.rejects(exportProfile(api,bot),/write failed/);assert.equal(notes,1);
});
