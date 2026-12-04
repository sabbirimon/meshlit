'use strict';
const find = id => document.getElementById(id);
const mode = find('mode'), operation = find('operation'), output = find('result');
const api = globalThis.MeshlitAutomaton;
for (const [id,label] of Object.entries(api.modes)) mode.add(new Option(label,id));
mode.value = localStorage.getItem('automaton.mode') || 'hybrid';
if (!mode.value) mode.value = 'hybrid';
function hint() {
    clearReview();
    find('hint').textContent = api.choices(mode.value).find(op => op.id === operation.value)?.hint || '';
}
function clearReview() {
    window.automatonReview = null;
    find('review').hidden = true;
}
function list() {
    operation.replaceChildren(...api.choices(mode.value).map(op => new Option(op.label,op.id)));
    hint();
}
list();
mode.onchange = () => { localStorage.setItem('automaton.mode',mode.value); list(); };
operation.onchange = hint;
let active;
find('run').onclick = async () => {
    if (active) return;
    clearReview();
    active = new AbortController();
    for (const control of [mode,operation,find('run'),find('data')]) control.disabled = true;
    find('cancel').disabled = false;
    try {
        const run = api.prepare(mode.value,operation.value,find('data').value);
        const result = await api.execute(run, {id:crypto.randomUUID(),sandbox:MeshlitTaskSandbox.runTask,
            step:text => { output.textContent = text; }}, active.signal);
        output.textContent = JSON.stringify(result,null,2);
        if (output.textContent.length <= 11000) {
            window.automatonReview = output.textContent;
            find('review').hidden = false;
        }
    } catch (error) { output.textContent = error.message; }
    finally {
        active = undefined;
        for (const control of [mode,operation,find('run'),find('data')]) control.disabled = false;
        find('cancel').disabled = true;
    }
};
find('cancel').onclick = () => active?.abort();
