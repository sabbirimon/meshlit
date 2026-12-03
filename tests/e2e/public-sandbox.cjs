// Run against extracted public packages. The Chromium check uses the exact worker shipped in the APK.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const path = require('node:path');
const { chromium } = require('playwright');

async function main() {
    const [vsix, apk] = process.argv.slice(2).map(p => path.resolve(p));
    const extension = path.join(vsix, 'extension');
    const { runTask } = require(path.join(extension, 'task-sandbox.cjs'));
    const numbers = [3,5,7];
    const sample = [{expected:'yes',baseline:'no',candidate:'yes'}];
    const desktop = await runTask('numeric-stats', numbers);
    assert.equal(desktop.median, 5);
    assert.equal((await runTask('paired-scores',sample)).improved,1);
    assert.equal((await runTask('text-stats','Hello world')).words,2);
    const assets = path.join(apk,'assets/task-sandbox');
    const allowed = new Set(await fs.readdir(assets));
    for (const name of ['core','worker','browser','payload']) {
        assert.deepEqual(await fs.readFile(path.join(extension,'task-sandbox-'+name+'.cjs')),
            await fs.readFile(path.join(assets,'task-sandbox-'+name+'.js')));
    }
    const server = http.createServer(async (req,res) => {
        const name=req.url.slice(1);
        if (!allowed.has(name)) {res.writeHead(404); res.end(); return;}
        res.setHeader('Content-Type',name.endsWith('.html')?'text/html':'text/javascript');
        res.end(await fs.readFile(path.join(assets,name)));
    });
    await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
    let browser;
    try {
        browser=await chromium.launch({executablePath:process.env.MESHLIT_TEST_CHROMIUM || undefined});
        const tab=await browser.newPage();
        await tab.goto('http://127.0.0.1:'+server.address().port+'/index.html');
        await tab.selectOption('#task','numeric-stats');
        await tab.fill('#data',JSON.stringify(numbers));
        await tab.click('#run');
        await tab.locator('#result').filter({hasText: '"median"'}).waitFor();
        assert.deepEqual(JSON.parse(await tab.textContent('#result')),desktop);
        const { page }=require(path.join(extension,'welcome.cjs'));
        const brand=require(path.join(extension,'legacy/brand.cjs'));
        await tab.addInitScript(()=>{window.sent=[];window.acquireVsCodeApi=()=>({postMessage:m=>window.sent.push(m)});});
        await tab.route('https://studio.test/',r=>r.fulfill({contentType:'text/html',body:page('nonce',true,brand.markup)}));
        await tab.goto('https://studio.test/');
        assert(await tab.locator('#prompt').isVisible());
        assert(!(await tab.locator('#setup').isVisible()));
        await tab.locator('#prompt').fill('/sandbox [3,5,7]');
        await tab.locator('#send').click();
        assert.deepEqual(await tab.evaluate(()=>sent.at(-1)),{op:'sandboxTask',draft:'[3,5,7]'});
        console.log(JSON.stringify({scope:'Packaged VSIX and APK assets in desktop Node and Chromium',node:process.version,
            chromium:browser.version(),verifiedGuestFiles:4,freshComposerVisible:true,slashCommandDispatched:true,
            numeric:desktop,oneLabelImproved:true,twoWordsCounted:true},null,2));
    } finally {
        if(browser) await browser.close();
        server.closeAllConnections();
        await new Promise(resolve=>server.close(resolve));
    }
}
main().catch(err=>{console.error(err);process.exitCode=1;});
