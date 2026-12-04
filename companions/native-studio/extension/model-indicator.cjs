'use strict';

function modelIndicator(route, server, working, onDemand) {
    if (working) return {state:'working', label:'Working', detail:'A model request is in progress.'};
    if (route.kind === 'asset') return {state:'off', label:'Not loaded', detail:'The local runtime loads this model for each message.'};
    if (route.kind !== 'local' && route.kind !== 'import') {
        const host = route.hostName || new URL(route.base).host;
        return {state:'remote', label:'Remote', detail:'Requests go to '+host+'. The host manages model loading.'};
    }
    if (server.modelFile === (route.kind === 'import' ? route.file : undefined)) {
        if (server.route) return {state:'ready', label:'Ready', detail:'Loaded in memory on this device and ready to reply.'};
        if (server.pending) return {state:'loading', label:'Loading', detail:'Verifying and loading the model on this device.'};
        if (server.failure) return {state:'error', label:'Error', detail:server.failure};
    }
    const detail = onDemand ? 'Your next message will load this model automatically.' : 'Open Models & providers and choose Load to start this model.';
    return {state:'off', label:'Not loaded', detail};
}

module.exports = {modelIndicator};
