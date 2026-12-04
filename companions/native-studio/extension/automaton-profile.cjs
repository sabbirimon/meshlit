'use strict';
const fs = require('node:fs/promises');
const path = require('node:path');
const {Worker, isMainThread, parentPort, workerData} = require('node:worker_threads');

function readState(file) {
    let DatabaseSync;
    try { ({DatabaseSync} = require('node:sqlite')); }
    catch { throw Error('Original database inspection requires a Studio host with node:sqlite.'); }
    const db = new DatabaseSync(file, {readOnly:true});
    try {
        db.exec('PRAGMA query_only=ON; PRAGMA trusted_schema=OFF; BEGIN');
        const tables = new Set(db.prepare("SELECT name FROM pragma_table_list WHERE schema='main' AND type='table'").all().map(row=>row.name));
        for (const name of ['kv','schema_version','turns','skills','heartbeat_entries','children']) {
            if (!tables.has(name)) throw Error('This file lacks the required Conway state tables.');
        }
        return db.prepare(`SELECT (SELECT substr(value,1,40) FROM kv WHERE key='agent_state') AS state,
            (SELECT MAX(version) FROM schema_version) AS schemaVersion,
            (SELECT COUNT(*) FROM turns) AS turns, (SELECT COUNT(*) FROM skills WHERE enabled=1) AS enabledSkills,
            (SELECT COUNT(*) FROM heartbeat_entries WHERE enabled=1) AS enabledHeartbeats,
            (SELECT COUNT(*) FROM children) AS children`).get();
    } finally { db.close(); }
}
if (!isMainThread && workerData?.operation === 'readConwayState') {
    try { parentPort.postMessage({result:readState(workerData.file)}); }
    catch (error) { parentPort.postMessage({error:error.message}); }
}

async function snapshot(databasePath, signal) {
    if (!path.isAbsolute(databasePath)) throw Error('Select the absolute path to your original Automaton state.db in Automaton settings.');
    const stat = await fs.stat(databasePath).catch(() => null);
    if (!stat?.isFile()) throw Error('Original state database unavailable. Select an existing state.db in Automaton settings.');
    const deadline = AbortSignal.any([signal,AbortSignal.timeout(10000)]);
    deadline.throwIfAborted();
    const worker = new Worker(__filename,{workerData:{operation:'readConwayState',file:databasePath}});
    let abort;
    try {
        return await new Promise((resolve,reject)=>{
            abort = () => reject(deadline.reason);
            deadline.addEventListener('abort',abort,{once:true});
            worker.once('error',reject);
            worker.once('exit',()=>reject(Error('Conway profile reader exited before returning a snapshot.')));
            worker.once('message',msg=>msg.error ? reject(Error(msg.error)) : resolve(msg.result));
            if (deadline.aborted) abort();
        });
    } finally {
        deadline.removeEventListener('abort',abort);
        await worker.terminate();
    }
}
module.exports = {snapshot};
