// Shared with the Android offline workspace. Keep host access in injected adapters.
(function (root) {
    'use strict';
    const conway = typeof module === 'object' ? require('./conway-automaton.cjs') : root.ConwayAutomaton;
    const revision = 'd8f816881fd24b6f5e3d616e59edec387a447667';
    const modes = {original:'Original Conway', meshlit:'Meshlit', hybrid:'Hybrid'};
    const operations = [
        {id:'plan', label:'Validate a Conway plan', modes:['original'], hint:'Paste Conway PlannerOutput JSON.'},
        {id:'skill', label:'Inspect a Conway skill', modes:['original'], hint:'Paste the contents of a SKILL.md file.'},
        {id:'status', label:'Inspect original runtime state', modes:['original'], needs:'status'},
        {id:'numeric-stats', label:'Summarize numbers', modes:['hybrid','meshlit'], hint:'Enter a JSON array, for example [2,4,6].'},
        {id:'text-stats', label:'Count text', modes:['hybrid','meshlit'], hint:'Enter the text to count.'},
        {id:'paired-scores', label:'Compare predictions', modes:['hybrid','meshlit'], hint:'Enter JSON rows with expected, baseline and candidate labels.'},
        {id:'ask', label:'Ask the selected model', modes:['meshlit'], needs:'infer', hint:'Enter the task for the selected Studio model.'},
        {id:'explain-stats', label:'Measure numbers locally and explain the result with the selected model', modes:['hybrid'], needs:'infer', hint:'Enter a JSON array. Only the resulting statistics go to the displayed model.'},
        {id:'plan-goal', label:'Draft a plan with Conway and the selected model', modes:['hybrid'], needs:'infer', hint:'Describe the goal to plan.'}
    ];
    function choices(mode, host = {}) {
        return operations.filter(op => op.modes.includes(mode) && (!op.needs || typeof host[op.needs] === 'function'));
    }
    function prepare(mode, operation, input, host = {}) {
        if (!choices(mode, host).some(op => op.id === operation)) throw Error('Operation unavailable for this mode and host.');
        if (typeof input !== 'string' || input.length > 16000) throw Error('Use up to 16,000 characters per run.');
        if (operation !== 'status' && !input.trim()) throw Error('Enter a task input.');
        const value = ['numeric-stats','paired-scores','plan','explain-stats'].includes(operation) ? JSON.parse(input) : input;
        let plan;
        if (mode === 'hybrid' && operation !== 'plan-goal') {
            // Run exactly the reviewed operation. Imported plans never grant tool privileges.
            const task = (title, role, dependencies) => ({title, description:title, agentRole:role,
                dependencies, estimatedCostCents:0, priority:0, timeoutMs:10000});
            plan = conway.validatePlannerOutput({analysis:'Offline data processing', strategy:'Compute, then report.',
                tasks:[task(operation === 'explain-stats' ? 'numeric-stats' : operation,'sandbox',[]),
                    task(operation === 'explain-stats' ? 'Explain statistics' : 'Report result',
                        operation === 'explain-stats' ? 'analyst' : 'studio',[0])],
                customRoles:[], risks:[], estimatedTotalCostCents:0, estimatedTimeMinutes:1});
        }
        return {mode, operation, value, plan};
    }
    async function execute(run, host, signal) {
        const {mode, operation, value, plan} = run;
        const steps = [];
        function step(label) {
            signal.throwIfAborted();
            steps.push(label);
            host.step?.(label);
        }
        let result;
        if (operation === 'plan') {
            step('Conway · validate plan and dependencies');
            result = conway.validatePlannerOutput(value);
        } else if (operation === 'skill') {
            step('Conway · parse skill');
            const skill = conway.parseSkillMd(value, 'imported/SKILL.md', 'builtin');
            if (!skill) throw Error('Invalid Conway skill frontmatter.');
            result = {name:skill.name, description:skill.description, requirements:skill.requires || {},
                autoActivate:skill.autoActivate, instructions:skill.instructions};
        } else if (operation === 'status') {
            step('Conway · read profile snapshot');
            result = await host.status(signal);
        } else if (operation === 'ask') {
            step('Meshlit · ' + host.route);
            result = await host.infer([{role:'user', content:value}], signal);
        } else if (operation === 'plan-goal') {
            step('Conway planner · ' + host.route);
            const goal = {id:host.id, title:value, description:value, status:'active', strategy:null, rootTasks:[],
                expectedRevenueCents:0, actualRevenueCents:0, createdAt:new Date().toISOString(), deadline:null};
            // This planning session has one model and no assigned Conway funds or wallet.
            const context = {creditsCents:0, usdcBalance:0, survivalTier:'unfunded planning session',
                availableRoles:['analyst'], customRoles:[], activeGoals:[], recentOutcomes:[], marketIntel:'',
                idleAgents:1, busyAgents:0, maxAgents:1, workspaceFiles:[]};
            result = await conway.planGoal(goal, context, {chat:async request => ({
                content:await host.infer(request.messages, signal, true)
            })});
            step('Conway · validated planner response and dependencies');
        } else if (plan) {
            step('Conway · validated ' + plan.tasks.length + ' dependent tasks');
            const completed = new Map();
            for (const [index, task] of plan.tasks.entries()) {
                if (!task.dependencies.every(dependency => completed.has(dependency))) throw Error('Unfinished task dependency.');
                const prior = completed.get(task.dependencies[0]);
                if (task.agentRole === 'sandbox') {
                    step('Meshlit · local WebAssembly · ' + task.title);
                    result = await host.sandbox(task.title, value, {signal});
                } else if (task.agentRole === 'analyst') {
                    step('Meshlit · explain statistics · ' + host.route);
                    const explanation = await host.infer([{role:'user',content:'Explain the following calculated statistics briefly. Use only these measurements.\n'+JSON.stringify(prior)}],signal);
                    result = {measurements:prior, explanation};
                } else if (task.agentRole === 'studio') {
                    step('Meshlit · report completed sandbox result');
                    result = prior;
                } else {
                    throw Error('Unsupported hybrid task role.');
                }
                completed.set(index,result);
            }
        } else {
            step('Meshlit · local WebAssembly · ' + operation);
            result = await host.sandbox(operation, value, {signal});
        }
        signal.throwIfAborted();
        return {version:1, runId:host.id, mode, operation, conwayRevision:mode === 'meshlit' ? undefined : revision, steps, result};
    }
    const api = {revision, modes, choices, prepare, execute};
    if (typeof module === 'object') module.exports = api;
    else root.MeshlitAutomaton = api;
})(globalThis);
