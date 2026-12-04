'use strict';

// The bundled llama.cpp server uses one JSON event per SSE data line.
async function readCompletion(stream, publish, signal) {
    const decoder = new TextDecoder();
    let buffer='', content='', summary='', usage, timings, ended=false, finished=false, size=0;
    function event(line) {
        if (!line.startsWith('data:')) return;
        const data=line.slice(5).trim();
        if (!data) return;
        if (data==='[DONE]') { ended=true; return; }
        const chunk=JSON.parse(data);
        if (chunk.error) throw Error('Model stream returned an error.');
        usage=chunk.usage ?? usage;
        timings=chunk.timings ?? timings;
        const choice=chunk.choices?.[0];
        if (choice?.finish_reason) finished=true;
        const delta=choice?.delta;
        if (typeof delta?.reasoning_summary==='string') summary=(summary+delta.reasoning_summary).slice(0,4000);
        if (typeof delta?.content==='string' && delta.content) {
            content+=delta.content;
            if (content.length>128000) throw Error('Response exceeds the Studio limit');
            publish(content);
        }
    }
    for await (const block of stream) {
        signal?.throwIfAborted();
        size+=block.length;
        if(size>4*1024*1024) throw Error('Response exceeds the Studio limit');
        buffer+=decoder.decode(block,{stream:true});
        let split;
        while ((split=buffer.indexOf('\n'))!==-1 && !ended) {
            event(buffer.slice(0,split));
            buffer=buffer.slice(split+1);
        }
        if (ended) break;
    }
    if (!ended) event(buffer+decoder.decode());
    signal?.throwIfAborted();
    if (!ended && !finished) throw Error('Model stream ended before the reply finished.');
    return {choices:[{message:{content,reasoning_summary:summary}}],usage,timings};
}
module.exports={readCompletion};
