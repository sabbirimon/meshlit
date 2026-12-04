const test=require('node:test'),assert=require('node:assert/strict');
const {readCompletion}=require('./reply-stream.cjs');
const {httpUrl,choose}=require('./chat-browser.cjs');
const vm=require('node:vm');
test('model SSE handles UTF-8 fragmentation and usage without exposing raw reasoning',async()=>{
    const json=x=>'data: '+JSON.stringify(x)+'\r\n\r\n';
    const bytes=Buffer.from(json({choices:[{delta:{reasoning_content:'internal',content:'Hi 🌟'}}]})+
        json({choices:[{delta:{content:' there',reasoning_summary:'Short summary.'},finish_reason:'stop'}]})+
        json({choices:[],usage:{completion_tokens:3},timings:{predicted_per_second:9}})+'data: [DONE]\n\n');
    const parts=[];async function* chunks(){for(let i=0;i<bytes.length;i+=3)yield bytes.subarray(i,i+3)}
    const result=await readCompletion(chunks(),s=>parts.push(s));
    assert.deepEqual(parts,['Hi 🌟','Hi 🌟 there']);assert.equal(result.choices[0].message.reasoning_summary,'Short summary.');
    assert.equal(result.usage.completion_tokens,3);assert.equal(result.timings.predicted_per_second,9);
    await assert.rejects(readCompletion([Buffer.from(json({choices:[{delta:{content:'Hi'}}]}))],()=>{}),/before the reply finished/);
});
test('browser opens the reviewed URL in an integrated view and validates URL schemes',async()=>{
    for(const url of ['https://a:b@site.com','file:///tmp/local','javascript:alert(1)'])assert.throws(()=>httpUrl(url));
    const calls=[];
    await choose({window:{showQuickPick:async rows=>rows.find(x=>x.kind==='studio'),showInputBox:async()=>'https://example.org/'},
        commands:{getCommands:async()=>['workbench.action.browser.open'],executeCommand:(...v)=>calls.push(v)}},{globalState:{get(){},async update(){}}});
    assert.deepEqual(calls,[['workbench.action.browser.open',{url:'https://example.org/',openToSide:true}]]);
});
test('library references survive relaunch, support spaces and reversible trash without changing files', t=>{
    try{require('node:sqlite')}catch{return t.skip('Node SQLite unavailable')}
    const {Library}=require('./studio-library.cjs'),fs=require('node:fs'),path=require('node:path'),os=require('node:os');
    const dir=fs.mkdtempSync(path.join(os.tmpdir(),'studio-library-'));t.after(()=>fs.rmSync(dir,{recursive:true,force:true}));
    const file=path.join(dir,'sample.csv');fs.writeFileSync(file,'a,b');
    let db=new Library(dir);const space=db.create('Receipts');db.add(file,true,space);
    const [item]=db.snapshot().items;assert.equal(item.type,'Sheets');assert.equal(item.received,1);assert.equal(item.space,space);
    db.trash(item.id,true);db.close();db=new Library(dir);
    assert.equal(db.snapshot().items[0].trashed,1);assert.equal(fs.readFileSync(file,'utf8'),'a,b');
    db.trash(item.id,false);db.move(item.id,null);assert.equal(db.snapshot().items[0].space,null);db.close();
    new vm.Script(require('./studio-library-view.cjs').page('n').match(/<script nonce="n">([\s\S]*?)<\/script>/)[1]);
});
