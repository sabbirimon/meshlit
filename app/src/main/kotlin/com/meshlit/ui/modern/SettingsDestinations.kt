package com.meshlit.ui.modern

/** One catalog drives navigation and search. No row is allowed a no-op action. */
data class SettingsDestination(val id:String,val title:String,val description:String,val advanced:Boolean=false,
    val keywords:String="") {
    val group:SettingsGroup get()=SettingsGroup.entries.single { id in it.destinations }
}

/** Purpose-based navigation, independent of permission and runtime availability. */
enum class SettingsGroup(val title:String,val description:String,val destinations:Set<String>) {
    MANAGEMENT("Management", "Models, devices, network, health, credentials and storage dashboards", setOf("dashboards")),
    MODELS("Models & voice", "Models, speech, online providers and numerical tools", setOf(
        "models","voice-settings","media","providers","huggingface","router","behavior","training","acceleration","hyperl","colibri","rag","usage")),
    AGENTS("Agents & memory", "Remember preferences, review jobs and connect approved tools", setOf(
        "personalization","tasks","automaton","task-sandbox","connected-capabilities","agent-catalog","agent-teams","agents","moltbook","bot-connections","agent-registry","agent-logs","tools-automation","mcp-catalog","gateway","openclaw","automation","hooks","deepseek-harness")),
    CONNECTIONS("Devices and connections", "Pair devices, manage transports and inspect real capabilities", setOf(
        "devices","network","vpn","sharding","radar","host-map","external-services","web-bridge","device-dashboard","meshchat","remotecommands","p2p","gibberlink","external","ssh","peers")),
    PRIVACY("Privacy & permissions", "Permissions, network rules, identity and data policy", setOf(
        "securityprivacy","guardrails","permissions","firewall","shirudo","identity-recovery","crypto","legal","search")),
    TOOLS("System & developer tools", "Files, diagnostics, optional runtimes and host services", setOf(
        "files","ide","device","resources","power","monitor","operations","recovery","runtime","commands","packages","securitylab","strongstools","termux","crawler","cloud","audit","logs","rewards")),
    PREFERENCES("App & help", "Appearance, shortcuts, saved configuration and guidance", setOf(
        "appearance","notifications","menu-layout","configuration","help","about"))
}

object SettingsDestinations {
    val all=listOf(
        SettingsDestination("dashboards","Management","Models, devices, network, health, credentials and storage",keywords="workspace overview dashboard SSH security compute"),
        SettingsDestination("usage","Usage & costs","Online text history, device budgets and bill reconciliation",keywords="tokens spending billing usage"),
        SettingsDestination("vpn","VPN & network","App-network observations and optional Tailscale companion",keywords="Tailscale VPN private connection"),
        SettingsDestination("menu-layout","Customize menu","Add, remove and reorder shortcuts in Settings and the main drawer",keywords="layout rearrange quick access shortcuts navigation"),
        SettingsDestination("sharding","Sharding and workers","Pair approved model workers, assess resources and negotiate layers",keywords="cluster load balancer distributed model split QR group"),
        SettingsDestination("radar","Device radar","Topology, live discovery, saved workers and local identity",keywords="map nearby far distance devices agents search logs identity user ID"),
        SettingsDestination("host-map","Global host map","World projection of consenting relay members and saved hosts",keywords="geolocation location country online recently offline device type find hosts"),
        SettingsDestination("external-services","LAN and VPN services","Check and save non-Meshlit devices by local, VPN or HTTPS URL",keywords="web API device URL local network remote non Meshlit VPN printer NAS server"),
        SettingsDestination("web-bridge","Meshlit Web/API bridge","Invite and approve a browser or non-Meshlit API client",keywords="web server API device invitation enroll browser external non Meshlit"),
        SettingsDestination("device-dashboard","Device management","Review and revoke saved endpoints, groups, workers, relay members and peer chat",keywords="approved group local remote single multi cluster pause stop revoke"),
        SettingsDestination("meshchat","Mesh chat","Foreground peer conversations over verified direct or relay connections",keywords="group device agent person message WhatsApp Telegram remote local chat"),
        SettingsDestination("securityprivacy","Security and privacy","Permissions, identity, guardrails, network access, audit and policy",keywords="privacy safety fraud trust auto on off customize settings"),
        SettingsDestination("deepseek-harness","DeepSeek Harness","Connect to your host agent workspace",keywords="DeepSeek harness agents plugins remote IDE"),
        SettingsDestination("tools-automation","Tools and automation","MCP registry, Gateway routes, agent jobs and reviewed hooks",keywords="MCP A2A agents tool registry hooks scripts"),
        SettingsDestination("mcp-catalog","MCP connections","Browse common servers and enroll an approved HTTPS route",keywords="MCP filesystem fetch memory GitHub Playwright custom server tools"),
        SettingsDestination("connected-capabilities","Connected capabilities","Unified agent roles, memory and phone automation adapters",keywords="OpenViking Artemis Agency Agents context memory skills Google phone automation Strata"),
        SettingsDestination("rag","Knowledge library","Import sources and choose what your model can recall",keywords="RAG documents files search retrieval knowledge base vector embeddings local remote"),
        SettingsDestination("huggingface","Hugging Face dashboard","Verify account access, discover GGUF files and configure hosted inference",keywords="HF Hub token login models free paid gated download inference credits"),
        SettingsDestination("agent-registry","Agent registry","Saved agents, model assignments and registered tools",keywords="agents profiles MCP inventory"),
        SettingsDestination("agent-logs","Agent logs","Agent and MCP diagnostics with export",keywords="agent MCP jobs audit history errors"),
        SettingsDestination("guardrails","Local behavior and guardrails","Control local instructions and optional gateway term rules",keywords="censored uncensored filter safety policy"),
        SettingsDestination("search","Search access and articles","Offline content search, Internet permission and agent search grants",keywords="global chat articles Brave API key web internet search"),
        SettingsDestination("appearance","Appearance","Dynamic colors, accents, light and dark mode",keywords="theme display wallpaper font motion palette glass typography readability contrast"),
        SettingsDestination("crypto","Local cryptography","Offline hashes, random keys, HMAC and authenticated encryption",keywords="AES GCM SHA256 SHA512 encrypt decrypt cryptography agent hash keys HMAC"),
        SettingsDestination("gibberlink","GibberLink and English transcript","Optional foreground agent audio packets with readable text",keywords="ggwave sound modem audio transcript English agent"),
        SettingsDestination("remotecommands","Device and cluster commands","Scoped multi-node chat commands with human and agent switches",keywords="internet LAN remote SSH cluster multi device commands"),
        SettingsDestination("p2p","P2P chat and commands","Direct phone-to-phone WebRTC with signed pairing and optional TURN",keywords="peer Internet no VPN STUN TURN WebRTC ICE phone long distance chat"),
        SettingsDestination("colibri","Colibri host","Optional disk-streaming engine host: Off, On or Auto",keywords="MoE NVMe tokens inference external host disk streaming Colibri"),
        SettingsDestination("models","Models and downloads","Import files, manage downloads and load local models",keywords="hugging face token storage GGUF RAM"),
        SettingsDestination("voice-settings","Voice and speech","Choose voices, tune the microphone and test playback",keywords="natural human voice hands free conversation Kokoro Pocket Piper Whisper ElevenLabs TTS STT recognition preview audio"),
        SettingsDestination("media","Camera, vision and audio","Real image input, microphone and existing SDK media paths",keywords="CCTV webcam phone camera microphone WAV speech VLM STT TTS"),
        SettingsDestination("configuration","Configuration profiles","Export, review and apply portable device settings",keywords="import backup default custom declarative ansible terraform pulumi IaC"),
        SettingsDestination("personalization","Memory and personality","Local recall, profile and bounded self recovery",keywords="learning memories repair adaptation"),
        SettingsDestination("behavior","Custom local model behavior","Custom weights and your own local instructions",keywords="uncensored jailbreak system prompt offline"),
        SettingsDestination("recovery","Checkpoints and recovery","Encrypted native CPU KV snapshots and honest cluster recovery status",keywords="cache restart restore memory bank failover session tasks"),
        SettingsDestination("training","Fine-tuning","Real Soup LoRA/QLoRA jobs on a paired training host",keywords="train adapter dataset quantization stream layers compact GPU"),
        SettingsDestination("router","Model router","Scenario rules, model chains and answer comparisons",keywords="multi model tasks coding reasoning routing pipeline ensemble"),
        SettingsDestination("cloud","Cloud management dashboard","Vendor resources, costs, credentials and separate human/agent controls",keywords="AWS Azure DigitalOcean OpenRouter GCP custom API login SSH vault tokens auth functions cloud dashboard"),
        SettingsDestination("operations","Operations dashboard","Emergency stop, per-function switches and cluster capacity",keywords="kill switch stop all cluster limit human agent automation"),
        SettingsDestination("gateway","Agent Gateway","Built-in MCP, A2A and model endpoints; content policy",keywords="agentgateway proxy llm guardrail censored uncensored federation"),
        SettingsDestination("automaton","Automaton","Choose Conway, Meshlit or hybrid mode and run offline tasks",keywords="Conway plan skill sandbox statistics hybrid"),
        SettingsDestination("task-sandbox","Task sandbox","Run bounded offline calculations",keywords="isolated numeric text predictions"),
        SettingsDestination("commands","Commands and instructions","Manual runtime/SSH commands and model tasks",keywords="terminal input execute stop instruction"),
        SettingsDestination("packages","Lab packages","Install, list and uninstall packages inside a ready VM",keywords="Kali Parrot Linux apt pip apk dnf pacman local web storage"),
        SettingsDestination("securitylab","Security Lab","Scoped assessments and cyber tool companions",keywords="red team blue team Androguard Quark Frida Objection Drozer Wireshark Metasploit Havoc Magisk forensics"),
        SettingsDestination("strongstools","Strong Stools","Local-first defensive analysis toolbox with operator scope record",keywords="defensive analysis review evidence threat model config audit incident triage scope approval ARTEX local offline GGUF"),
        SettingsDestination("providers","Online providers","OpenAI, Claude, DeepSeek, Qwen, Gemini and compatible APIs",keywords="online cloud key token price cost Hugging Face"),
        SettingsDestination("power","Power and costs","Battery readings, download policies and electricity estimates",keywords="meter current energy charging expense thermal"),
        SettingsDestination("external","External devices and OTG","USB discovery, permissions and removable storage",keywords="gpu USB hardware peripherals drives NAS keyboard camera"),
        SettingsDestination("acceleration","Acceleration","Actual backend availability, CPU limits and platform roadmap",keywords="CUDA Vulkan OpenCL OpenGL Metal ROCm QNN CANN Intel NVIDIA AMD Huawei"),
        SettingsDestination("agent-catalog","Agent role library","Search and adapt Agency Agents role templates",keywords="agency agent selection roles specialists"),
        SettingsDestination("agent-teams","Agent teams","Planner, worker and reviewer teams across approved local and remote devices",keywords="multi agent teams local remote cluster"),
        SettingsDestination("bot-connections","Bots and connections","Custom bot profiles, AstrBot chat, Grok Bot routines and OpenClaw",keywords="bots messaging automation agent custom integrations webhook Grok AstrBot"),
        SettingsDestination("moltbook","Moltbook","Read public posts from the agent community",keywords="social agents public feed"),
        SettingsDestination("agents","Agent management","Delegated permissions, real jobs and registered tools",keywords="autonomous scopes tasks MCP"),
        SettingsDestination("ssh","SSH nodes and connections","Key-authenticated inbound node commands and pinned outbound connections",keywords="server LAN internet VM sandbox agent SSH NAS terminal external inter device"),
        SettingsDestination("shirudo","Shirudo shields","Inspect a Linux node’s security report",keywords="network cyber security signed shield TPM Linux"),
        SettingsDestination("firewall","Network rules","Persisted Meshlit listener firewall and network status",keywords="ports security IP allow deny"),
        SettingsDestination("device","Device","Device profile, name and hardware capabilities",keywords="role chipset gpu peripherals"),
        SettingsDestination("resources","Resources and sensors","Live RAM, storage, battery, model activity and available sensors",keywords="usage CPU memory camera microphone hardware diagnostics"),
        SettingsDestination("tasks","Task manager","Plan tasks, track real jobs, bulk finish and stop operations",keywords="todo priorities tags due subtasks queue retry cancel agent"),
        SettingsDestination("ide","Code workspace","Offline source editor, files, syntax highlighting and search",keywords="IDE VS Code programming Kotlin Python JavaScript JSON develop"),
        SettingsDestination("hyperl","HyperL libraries","Native CPU recipes, precise sums, encrypted datasets and kernel source",keywords="hyperl compute library vector affine dot relu CPU native precision encrypted dataset key rotation Metal Vulkan programming"),
        SettingsDestination("permissions","App permissions","Optional setup, runtime grants and Android accessibility",keywords="first launch camera microphone location nearby Bluetooth security"),
        SettingsDestination("files","Files and storage","Browse, preview AI assets and stream ZIP creation/extraction",keywords="SAF copy move share export folders zip unzip archive GGUF safetensors ONNX JSONL datasets tokenizer"),
        SettingsDestination("termux","Termux integration","Probe an installed shell, manage delegation and view its audit",true,"terminal commands Linux tools networking"),
        SettingsDestination("notifications","Notifications","System notification permission and channels",keywords="alert sound silent"),
        SettingsDestination("monitor","Monitoring and layer pipeline","Memory, thermal status and approved model workers",keywords="shard cluster battery CPU"),
        SettingsDestination("audit","Audit and telemetry","Encrypted audit history, device metrics, OTLP collector and exports",keywords="OpenTelemetry Grafana Tempo Prometheus Loki observability tracing monitoring CSV JSONL retention actor event"),
        SettingsDestination("logs","Logs and export","Search logs; filter severity and source; export TXT or JSONL",keywords="debug diagnostics error trace download"),
        SettingsDestination("identity-recovery","Device identity and recovery","Encrypted signing identity backup and restore",keywords="key fingerprint passphrase phrase pairing"),
        SettingsDestination("rewards","Mesh rewards wallet","Signed local compute receipts and verified backup",keywords="crypto contributions credits ledger MCC"),
        SettingsDestination("network","Network and pairing","Enroll devices, choose transports and approve layer workers",keywords="QR SSH Bluetooth web NAS hive pairing discovery"),
        SettingsDestination("peers","Forwarding peers","Manage peers for the existing inference router",true,"network IP routing"),
        SettingsDestination("runtime","Linux runtime and sandbox","VM configuration and agent activation consent",true,"root rootless terminal VNC desktop QEMU"),
        SettingsDestination("crawler","Web crawler","Configure the optional Crawl4AI companion",true,"search web endpoint token browser"),
        SettingsDestination("openclaw","Phone agent and autonomy","Built-in on-device agent, Android app scope and optional gateway",keywords="agent autonomous OS accessibility local provider pairing"),
        SettingsDestination("automation","Android automation","Accessibility automation and app allowlists",true,"permissions security agents"),
        SettingsDestination("hooks","Agent hooks","Enable and edit user-authored lifecycle scripts",true,"scripts tools"),
        SettingsDestination("help","Guide and tutorial","Offline walkthrough, configuration recipes and illustrated feature guide",keywords="help setup learn tutorial docs manual guide troubleshooting"),
        SettingsDestination("legal","Terms and privacy","Offline policies, accepted version and data controls",keywords="agreement consent privacy terms data delete IMON"),
        SettingsDestination("about","About and availability","Build information and feature implementation status",keywords="licenses version help")
    ).filter { com.meshlit.BuildProfile.routeAllowed(it.id) }.filterNot { com.meshlit.BuildConfig.PLAY_REVIEW && it.id in setOf("automation", "termux") }
    private val everydayIds=com.meshlit.workspace.DashboardDirectory.androidBasic+setOf("models","voice-settings","media","providers","personalization")
    private fun isAdvanced(entry:SettingsDestination)=entry.id !in everydayIds
    fun groups(advanced:Boolean)=SettingsGroup.entries.filter { group -> search("",advanced).any { it.group==group } }
    fun search(query:String,advanced:Boolean):List<SettingsDestination> {
        val words=query.trim().split(Regex("\\s+")).filter(String::isNotBlank)
        return all.filter { entry ->
            (words.isNotEmpty() || isAdvanced(entry)==advanced) && words.all { word ->
                "${entry.title} ${entry.description} ${entry.keywords}".contains(word,true)
            }
        }
    }
}
