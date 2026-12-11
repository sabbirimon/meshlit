// Original Meshlit adapter for the pinned Suparagent portable agent v1 format.
// See companions/suparagent/README.md for provenance and import limitations.
const {Buffer}=require('node:buffer');
function documentFor(bot){
 if(!bot||typeof bot.name!=='string'||!bot.name.trim()||bot.name.length>60||/[\x00-\x1f\x7f]/.test(bot.name)||typeof bot.instructions!=='string'||!bot.instructions.trim()||bot.instructions.length>2000||/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]/.test(bot.instructions))throw Error('Invalid bot profile');
 // Deliberately omit provider/model IDs, paths, credentials, grants, histories,
 // notes, skills and schedules. The owner configures those in the companion.
 return {format:'suparagent.agent',version:1,agent:{name:bot.name,instructions:bot.instructions}};
}
async function exportProfile(vscode,bot,active=()=>true){
 const text=JSON.stringify(documentFor(bot),null,2)+'\n';
 const uri=await vscode.window.showSaveDialog({title:'Export bot name and instructions for Suparagent',saveLabel:'Export agent profile',filters:{'Suparagent agent JSON':['json']}});
 if(!uri||!active())return false;
 // VS Code can offer remote filesystem destinations. This bridge only exports
 // to a user-selected local file, never implicitly to a remote workspace.
 if(uri.scheme!=='file')throw Error('Choose a local file for the agent export');
 await vscode.workspace.fs.writeFile(uri,Buffer.from(text,'utf8'));
 void Promise.resolve(vscode.window.showInformationMessage('Agent profile exported. Import it in Suparagent, then choose its engine and workspace. The file includes your instructions; review them before sharing.')).catch(()=>{});
 return true;
}
module.exports={documentFor,exportProfile};
