const test = require('node:test');
const assert = require('node:assert/strict');
const {modelIndicator} = require('./model-indicator.cjs');
const {LocalServer} = require('./runtime.cjs');
const local = {kind:'local'};

test('composer readiness follows the selected server from startup through unload', async () => {
    const states = [];
    const server = new LocalServer('', () => states.push(modelIndicator(local,server,false,true).state));
    let finish;
    server.launch = () => new Promise(resolve => { finish = resolve; });
    const pending = server.start(new AbortController().signal);
    assert.deepEqual(states, ['loading']);
    finish({contextSize:4096});
    await pending;
    assert.equal(states.at(-1),'ready');
    assert.equal(modelIndicator(local,server,true,true).label,'Working');
    assert.equal(modelIndicator({kind:'import',file:'/another.gguf'},server,false,true).state,'off');
    server.stop();
    assert.equal(states.at(-1),'off');
});

test('failed startup is visible until retry or unload and cancellation is idle', async () => {
    const server = new LocalServer('');
    const state = () => modelIndicator(local,server,false,true);
    server.launch = async () => { throw Error('Insufficient memory'); };
    await assert.rejects(server.start(new AbortController().signal));
    assert.deepEqual(state(),{state:'error',label:'Error',detail:'Insufficient memory'});
    server.launch = async () => { throw new DOMException('Stopped','AbortError'); };
    await assert.rejects(server.start(new AbortController().signal));
    assert.equal(state().state,'off');
    assert.match(modelIndicator(local,server,false,false).detail,/choose Load/);
    assert.equal(modelIndicator({kind:'peer',hostName:'My Mac'},server,false,true).state,'remote');
});
