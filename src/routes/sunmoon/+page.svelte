<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { api } from '$lib/api';

  const PHASE_DURATION = 60;
  const BOOST_DURATION = 10;
  const BOOST_COOLDOWN = 30;
  const OFFLINE_CAP    = 8 * 3600;

  interface Building { id:string; name:string; desc:string; emoji:string; baseCost:number; baseRate:number; phase:'day'|'night'; reqPrestige?:number; reqAscension?:number; }
  interface Upgrade  { id:string; name:string; desc:string; costLight:number; costStars:number; }
  interface Meteor   { id:number; x:number; dur:number; delay:number; sz:number; clicked:boolean; }
  interface FloatMsg { id:number; text:string; x:number; y:number; }
  interface ExpeditionInstance { id:number; type:string; startTime:number; endTime:number; }

  // Costs grow much faster at high tiers — gap multiplier: T1→T2=15x, T3=25x, T4=50x, T5=100x, T6=200x…
  const DAY_BUILDINGS: Building[] = [
    { id:'solar_prism',     name:'Solar Prism',     desc:'Focuses sunlight into pure Light.',     emoji:'🔷', baseCost:10,         baseRate:0.5,    phase:'day'  },
    { id:'dawn_tower',      name:'Dawn Tower',      desc:'Tall spire that catches first light.',  emoji:'🗼', baseCost:150,        baseRate:3,      phase:'day'  },
    { id:'sunstone_altar',  name:'Sunstone Altar',  desc:'Ancient stone that stores sunfire.',    emoji:'🏛️', baseCost:3750,       baseRate:18,     phase:'day'  },
    { id:'observatory',     name:'Observatory',     desc:'Tracks solar patterns for energy.',     emoji:'🔭', baseCost:187500,     baseRate:120,    phase:'day'  },
    { id:'astral_forge',    name:'Astral Forge',    desc:'Forges raw starfire into pure Light.',  emoji:'⚗️', baseCost:18750000,   baseRate:700,    phase:'day'  },
    { id:'solar_nexus',     name:'Solar Nexus',     desc:'Converges all sunlight into one point.',emoji:'🌞', baseCost:3750000000, baseRate:4000,   phase:'day'  },
    { id:'dawn_singularity',name:'Dawn Singularity',desc:'A point of infinite light density.',    emoji:'✴️', baseCost:1.5e12,    baseRate:22000,  phase:'day'  },
    { id:'celestial_heart', name:'Celestial Heart', desc:'The beating core of a dying star.',     emoji:'💛', baseCost:9e14,      baseRate:120000, phase:'day',  reqPrestige:5  },
    { id:'void_sun',        name:'Void Sun',        desc:'A sun that feeds on void energy.',      emoji:'🌐', baseCost:9e17,      baseRate:600000, phase:'day',  reqPrestige:8  },
    { id:'cosmic_dawn',     name:'Cosmic Dawn',     desc:'Light from before time began.',         emoji:'🌅', baseCost:1.8e21,    baseRate:3000000,phase:'day',  reqPrestige:12 },
    { id:'eternal_sun',     name:'Eternal Sun',     desc:'The undying core of all creation.',     emoji:'♾️', baseCost:7.2e24,    baseRate:15000000,phase:'day', reqPrestige:20 },
  ];
  const NIGHT_BUILDINGS: Building[] = [
    { id:'lunar_well',      name:'Lunar Well',      desc:'Draws starlight from deep wells.',      emoji:'🌙', baseCost:10,         baseRate:0.5,    phase:'night'},
    { id:'star_forge',      name:'Star Forge',      desc:'Forges raw starlight into Stars.',      emoji:'⭐', baseCost:150,        baseRate:3,      phase:'night'},
    { id:'eclipse_chamber', name:'Eclipse Chamber', desc:'Harvests power during eclipses.',       emoji:'🌑', baseCost:3750,       baseRate:18,     phase:'night'},
    { id:'void_crystal',    name:'Void Crystal',    desc:'Crystallized void energy.',             emoji:'💜', baseCost:187500,     baseRate:120,    phase:'night'},
    { id:'nebula_shrine',   name:'Nebula Shrine',   desc:'Shrine attuned to distant nebulae.',    emoji:'🌌', baseCost:18750000,   baseRate:700,    phase:'night'},
    { id:'stellar_abyss',   name:'Stellar Abyss',   desc:'Stars collapse inward, releasing power.',emoji:'🕳️',baseCost:3750000000,baseRate:4000,  phase:'night'},
    { id:'void_nexus',      name:'Void Nexus',      desc:'Gateway between light and darkness.',   emoji:'🌀', baseCost:1.5e12,    baseRate:22000,  phase:'night'},
    { id:'cosmic_core',     name:'Cosmic Core',     desc:'The frozen heart of the universe.',     emoji:'🖤', baseCost:9e14,      baseRate:120000, phase:'night', reqPrestige:5  },
    { id:'dark_star',       name:'Dark Star',       desc:'A star of pure void.',                  emoji:'💀', baseCost:9e17,      baseRate:600000, phase:'night', reqPrestige:8  },
    { id:'void_moon',       name:'Void Moon',       desc:'A moon that swallows starlight.',       emoji:'🌒', baseCost:1.8e21,    baseRate:3000000,phase:'night', reqPrestige:12 },
    { id:'eternal_night',   name:'Eternal Night',   desc:'The darkness before the first star.',   emoji:'🌃', baseCost:7.2e24,    baseRate:15000000,phase:'night',reqPrestige:20 },
  ];

  interface ShardUpgrade { id:string; name:string; desc:string; cost:number; }
  const SHARD_UPGRADES: ShardUpgrade[] = [
    { id:'cosmic_insight',   name:'Cosmic Insight',   desc:'All production ×1.5 permanently.',          cost:3   },
    { id:'stellar_click',    name:'Stellar Click',     desc:'Click earns ×3 production.',                cost:5   },
    { id:'eclipse_mastery',  name:'Eclipse Mastery',   desc:'Boost cooldown −50%.',                      cost:8   },
    { id:'void_resonance',   name:'Void Resonance',    desc:'Phase switch bursts 30s of production.',    cost:15  },
    { id:'eternal_dawn',     name:'Eternal Dawn',      desc:'Start each prestige with 5× T1 buildings.', cost:30  },
    { id:'dark_convergence', name:'Dark Convergence',  desc:'All production ×3 permanently.',            cost:75  },
    { id:'singularity',      name:'Singularity',       desc:'All production ×10 permanently.',           cost:200 },
    { id:'omnipotence',      name:'Omnipotence',       desc:'All production ×50. True endgame.',         cost:750 },
  ];

  const UPGRADES: Upgrade[] = [
    // T1 unlocks — cheap early-game
    { id:'dawns_touch',    name:"Dawn's Touch",    desc:'Solar Prisms ×2.',              costLight:200,        costStars:0           },
    { id:'starweave',      name:'Starweave',        desc:'Lunar Wells ×2.',               costLight:0,          costStars:200         },
    // T2 unlocks
    { id:'tower_resonance',name:'Tower Resonance',  desc:'Dawn Towers & Star Forges ×2.', costLight:2000,       costStars:2000        },
    // Phase multipliers tier 1
    { id:'golden_hour',    name:'Golden Hour',      desc:'All day buildings ×2.',         costLight:20000,      costStars:0           },
    { id:'midnight_grace', name:'Midnight Grace',   desc:'All night buildings ×2.',       costLight:0,          costStars:20000       },
    // T3 unlocks
    { id:'altar_focus',    name:'Altar Focus',      desc:'Sunstone Altars & Eclipse Chambers ×2.', costLight:75000, costStars:75000 },
    // Boost upgrades
    { id:'solar_corona',   name:'Solar Corona',     desc:'Day boost duration ×2.',        costLight:400000,     costStars:0           },
    { id:'lunar_upg',      name:'Lunar Eclipse',    desc:'Night boost duration ×2.',      costLight:0,          costStars:400000      },
    // T4 unlocks
    { id:'lens_grind',     name:'Lens Grind',       desc:'Observatories & Void Crystals ×2.',      costLight:2000000,   costStars:2000000  },
    // All-buildings tier 1
    { id:'cosmic_harmony', name:'Cosmic Harmony',   desc:'All buildings ×2.',             costLight:10000000,   costStars:10000000    },
    // T5 unlocks
    { id:'forge_mastery',  name:'Forge Mastery',    desc:'Astral Forges & Nebula Shrines ×3.',     costLight:150000000, costStars:150000000},
    // Phase multipliers tier 2
    { id:'solar_flare',    name:'Solar Flare',      desc:'All day buildings ×3.',         costLight:1500000000, costStars:0           },
    { id:'lunar_tide',     name:'Lunar Tide',       desc:'All night buildings ×3.',       costLight:0,          costStars:1500000000  },
    // All-buildings tier 2
    { id:'convergence',    name:'Celestial Conv.',  desc:'All buildings ×5.',             costLight:2e10,       costStars:2e10        },
    // T6 unlocks
    { id:'nexus_core',     name:'Nexus Core',       desc:'Solar Nexus & Stellar Abyss ×3.',        costLight:5e11,      costStars:5e11     },
    // All-buildings tier 3
    { id:'celestial_sync', name:'Celestial Sync',   desc:'All buildings ×3.',             costLight:5e13,       costStars:5e13        },
    // All-buildings tier 4 — deep endgame
    { id:'void_cascade',   name:'Void Cascade',     desc:'All buildings ×5.',             costLight:5e16,       costStars:5e16        },
    { id:'eternal_rhythm', name:'Eternal Rhythm',   desc:'All buildings ×10.',            costLight:5e19,       costStars:5e19        },
  ];

  interface ExpType { id:string; name:string; emoji:string; durMs:number; costLight:number; costStars:number; rewardFrac:number; shardChance:number; }
  const EXP_TYPES: ExpType[] = [
    { id:'solar_scout',    name:'Solar Scout',     emoji:'🚀', durMs:30*60*1000,    costLight:500,    costStars:0,      rewardFrac:0.5, shardChance:0    },
    { id:'lunar_probe',    name:'Lunar Probe',      emoji:'🛸', durMs:60*60*1000,    costLight:0,      costStars:500,    rewardFrac:0.5, shardChance:0    },
    { id:'deep_recon',     name:'Deep Space Recon', emoji:'🔭', durMs:4*60*60*1000,  costLight:5000,   costStars:5000,   rewardFrac:0.5, shardChance:0.10 },
    { id:'eclipse_mission',name:'Eclipse Mission',  emoji:'🌑', durMs:8*60*60*1000,  costLight:25000,  costStars:25000,  rewardFrac:0.5, shardChance:0.50 },
    { id:'void_expedition',name:'Void Expedition',  emoji:'🌌', durMs:24*60*60*1000, costLight:100000, costStars:100000, rewardFrac:0.5, shardChance:1.00 },
  ];

  interface Achievement { id:string; name:string; desc:string; req:(g:AchCtx)=>boolean; reward:'light'|'stars'|'shards'; amount:number; }
  interface AchCtx { tl:number; ts:number; b:Record<string,number>; pc:number; ec:number; offeringCount:number; }

  const ACHIEVEMENTS: Achievement[] = [
    { id:'first_click',    name:'First Light',    desc:'Click the orb.',               req:(g)=>g.tl+g.ts>=1,            reward:'light',  amount:10    },
    { id:'first_building', name:'Constructor',    desc:'Buy your first building.',     req:(g)=>Object.values(g.b).some(n=>n>0), reward:'light', amount:50 },
    { id:'reach_1k',       name:'Rising',         desc:'Earn 1K total.',               req:(g)=>g.tl+g.ts>=1e3,          reward:'light',  amount:500   },
    { id:'reach_1m',       name:'Millionaire',    desc:'Earn 1M total.',               req:(g)=>g.tl+g.ts>=1e6,          reward:'stars',  amount:1000  },
    { id:'reach_1b',       name:'Billionaire',    desc:'Earn 1B total.',               req:(g)=>g.tl+g.ts>=1e9,          reward:'shards', amount:1     },
    { id:'reach_1t',       name:'Trillionaire',   desc:'Earn 1T total.',               req:(g)=>g.tl+g.ts>=1e12,         reward:'shards', amount:5     },
    { id:'prestige_1',     name:'Eclipse',        desc:'First prestige.',              req:(g)=>g.pc>=1,                 reward:'shards', amount:3     },
    { id:'prestige_5',     name:'Eclipse Master', desc:'5 prestiges.',                 req:(g)=>g.pc>=5,                 reward:'shards', amount:10    },
    { id:'all_day',        name:'Sun God',        desc:'Own all day building types.',  req:(g)=>DAY_BUILDINGS.every(b=>(g.b[b.id]??0)>0), reward:'light', amount:10000 },
    { id:'all_night',      name:'Moon God',       desc:'Own all night building types.',req:(g)=>NIGHT_BUILDINGS.every(b=>(g.b[b.id]??0)>0), reward:'stars', amount:10000 },
    { id:'expedition_1',   name:'Explorer',       desc:'Complete 1 expedition.',       req:(g)=>g.ec>=1,                 reward:'shards', amount:1     },
    { id:'expedition_10',  name:'Voyager',        desc:'Complete 10 expeditions.',     req:(g)=>g.ec>=10,                reward:'shards', amount:5     },
    { id:'daily_1',        name:'Devoted',        desc:'Use Daily Offering once.',     req:(g)=>g.offeringCount>=1,      reward:'shards', amount:2     },
  ];

  interface Constellation { id:string; name:string; emoji:string; reqEntries:number; reqLight:number; reqStars:number; bonus:string; mul?:number; special?:string; }
  const CONSTELLATIONS: Constellation[] = [
    { id:'orion',      name:"Orion's Belt", emoji:'✦✦✦', reqEntries:3,  reqLight:0,      reqStars:0,      bonus:'+15% all production', mul:1.15         },
    { id:'lyra',       name:'Lyra',         emoji:'🎵',   reqEntries:7,  reqLight:1000,   reqStars:0,      bonus:'+25% click power',    special:'click'  },
    { id:'cassiopeia', name:'Cassiopeia',   emoji:'💫',   reqEntries:15, reqLight:0,      reqStars:5000,   bonus:'+30% all production', mul:1.30         },
    { id:'andromeda',  name:'Andromeda',    emoji:'🌌',   reqEntries:30, reqLight:50000,  reqStars:50000,  bonus:'+50% all production', mul:1.50         },
    { id:'cygnus',     name:'Cygnus',       emoji:'🦢',   reqEntries:60, reqLight:500000, reqStars:500000, bonus:'×2 all production',   mul:2.00         },
  ];

  // ── State ─────────────────────────────────────────────────────────────────
  let light          = $state(0);
  let stars          = $state(0);
  let eclipseShards  = $state(0);
  let totalLight     = $state(0);
  let totalStars     = $state(0);
  let prestigeCount  = $state(0);
  let phase          = $state<'day'|'night'>('day');
  let phaseTimer     = $state(PHASE_DURATION);
  let boostActive    = $state(false);
  let boostTimer     = $state(0);
  let boostCooldown  = $state(0);
  let buildings      = $state<Record<string,number>>({});
  let upgrades       = $state<string[]>([]);
  let shardUpgrades  = $state<string[]>([]);
  let loaded         = $state(false);
  let notification   = $state('');
  let showPrestige   = $state(false);
  let saveTimer      = $state(0);
  let tab            = $state<'build'|'upgrades'|'expeditions'|'achievements'|'eclipse'>('build');
  let floats         = $state<FloatMsg[]>([]);
  let floatId        = 0;
  let meteors        = $state<Meteor[]>([]);
  let meteorId       = 0;
  let birdFlocks     = $state<{id:number; birds:{x:number;y:number;sz:number;dur:number;del:number;dx:number;dy:number}[]}[]>([]);
  let birdFlockId    = 0;
  let eventTimer     = 0;
  // Auto-buy
  let autoBuy        = $state<Record<string,number>>({});
  // Expeditions
  let expeditions    = $state<ExpeditionInstance[]>([]);
  let expId          = 0;
  let expeditionsCompleted = $state(0);
  let nowTick        = $state(Date.now());
  // Achievements
  let earnedAchievements = $state<string[]>([]);
  let offeringCount  = $state(0);
  let achCheckCounter = 0;
  let newAchievements = $state(0);
  // Constellations
  let unlockedConstellations = $state<string[]>([]);
  let journalEntries = $state(0);
  // Daily offering
  let lastDailyOffering = $state(0);

  // ── Void Ascension ────────────────────────────────────────────────────────
  let voidCrystals     = $state(0);
  let voidUpgrades     = $state<string[]>([]);
  let ascensionCount   = $state(0);
  let skillPoints      = $state(0);
  let skillTree        = $state<string[]>([]);
  // Crafting artifacts
  let artifacts        = $state<string[]>([]);

  let tickInterval: ReturnType<typeof setInterval>;
  let notifTimeout: ReturnType<typeof setTimeout>;

  // ── Helpers ───────────────────────────────────────────────────────────────
  function has(id: string)        { return upgrades.includes(id); }
  function hasShard(id: string)   { return shardUpgrades.includes(id); }
  function hasVoid(id: string)    { return voidUpgrades.includes(id); }
  function hasSkill(id: string)   { return skillTree.includes(id); }
  function hasArtifact(id: string){ return artifacts.includes(id); }
  function cnt(id: string)        { return buildings[id] ?? 0; }
  function bCost(b: Building)     { return Math.ceil(b.baseCost * Math.pow(1.18, cnt(b.id))); }

  function rate(b: Building): number {
    const n = cnt(b.id);
    if (n === 0) return 0;
    let r = b.baseRate * n;
    // Regular upgrades — T1
    if (b.id === 'solar_prism'    && has('dawns_touch'))    r *= 2;
    if (b.id === 'lunar_well'     && has('starweave'))       r *= 2;
    // T2
    if ((b.id === 'dawn_tower'    || b.id === 'star_forge')       && has('tower_resonance')) r *= 2;
    // T3
    if ((b.id === 'sunstone_altar'|| b.id === 'eclipse_chamber')  && has('altar_focus'))     r *= 2;
    // T4
    if ((b.id === 'observatory'   || b.id === 'void_crystal')     && has('lens_grind'))      r *= 2;
    // T5
    if ((b.id === 'astral_forge'  || b.id === 'nebula_shrine')    && has('forge_mastery'))   r *= 3;
    // T6
    if ((b.id === 'solar_nexus'   || b.id === 'stellar_abyss')    && has('nexus_core'))      r *= 3;
    // Phase multipliers
    if (b.phase === 'day'   && has('golden_hour'))    r *= 2;
    if (b.phase === 'night' && has('midnight_grace')) r *= 2;
    if (b.phase === 'day'   && has('solar_flare'))    r *= 3;
    if (b.phase === 'night' && has('lunar_tide'))     r *= 3;
    // All-buildings tiers
    if (has('cosmic_harmony'))  r *= 2;
    if (has('convergence'))     r *= 5;
    if (has('celestial_sync'))  r *= 3;
    if (has('void_cascade'))    r *= 5;
    if (has('eternal_rhythm'))  r *= 10;
    // Shard upgrades
    if (hasShard('cosmic_insight'))   r *= 1.5;
    if (hasShard('dark_convergence')) r *= 3;
    if (hasShard('singularity'))      r *= 10;
    if (hasShard('omnipotence'))      r *= 50;
    // Void upgrades
    if (hasVoid('void_sight'))    r *= 2;
    if (hasVoid('cosmic_void'))   r *= 10;
    if (hasVoid('void_infinity')) r *= 100;
    // Skill tree
    if (b.phase === 'day') {
      if (hasSkill('sol_1')) r *= 1.25;
      if (hasSkill('sol_2')) r *= 1.50;
      if (hasSkill('sol_3')) r *= 3;
      if (hasSkill('sol_4')) r *= 10;
    } else {
      if (hasSkill('lun_1')) r *= 1.25;
      if (hasSkill('lun_2')) r *= 1.50;
      if (hasSkill('lun_3')) r *= 3;
      if (hasSkill('lun_4')) r *= 10;
    }
    if (hasSkill('ecl_1')) r *= 1.25;
    if (hasSkill('ecl_3')) r *= 2;
    if (hasSkill('ecl_4')) r *= 5;
    // Artifacts
    if (hasArtifact('void_lens') || hasSkill('ecl_2'))
      r *= (1 + eclipseShards * (hasArtifact('void_lens') ? 0.10 : 0.05));
    else
      r *= (1 + eclipseShards * 0.02);
    // Constellations
    for (const cid of unlockedConstellations) {
      const c = CONSTELLATIONS.find(x => x.id === cid);
      if (c && c.mul) r *= c.mul;
    }
    return r;
  }

  const lightPerSec = $derived.by(() => DAY_BUILDINGS.reduce((s,b) => s + rate(b), 0));
  const starsPerSec = $derived.by(() => NIGHT_BUILDINGS.reduce((s,b) => s + rate(b), 0));

  function phaseMul(p: 'day'|'night') {
    if (phase !== p) return 0.1;
    return boostActive ? 2 : 1;
  }

  const prestigeThreshold = $derived(Math.floor(
    100000 * Math.pow(4, prestigeCount)
    * (hasVoid('void_mastery') ? 0.5 : 1)
    * (hasArtifact('cosmic_key') ? 0.5 : 1)
  ));
  const canPrestige        = $derived(totalLight + totalStars >= prestigeThreshold);
  const shardReward        = $derived(Math.max(1, Math.floor(Math.sqrt((totalLight + totalStars) / prestigeThreshold))));
  const boostMaxTime = $derived(
    BOOST_DURATION
    * (has('solar_corona') && phase === 'day'   ? 2 : 1)
    * (has('lunar_upg')    && phase === 'night' ? 2 : 1)
  );

  const orbCount = $derived.by(() => {
    const cur = phase === 'day' ? light : stars;
    return Math.min(10, Math.max(1, cur >= 1 ? Math.floor(Math.log10(cur)) + 1 : 1));
  });

  const canOffer = $derived(Date.now() - lastDailyOffering >= 24*60*60*1000);

  const anyExpComplete = $derived(expeditions.some(e => e.endTime <= nowTick));

  // ── Tick ──────────────────────────────────────────────────────────────────
  function tick(dt = 1) {
    nowTick = Date.now();
    const timeDt = boostActive ? dt * 2 : dt;
    const lg = lightPerSec * phaseMul('day')   * dt;
    const sg = starsPerSec * phaseMul('night') * dt;
    light += lg; totalLight += lg;
    stars += sg; totalStars += sg;

    // Auto-buy — skip locked buildings
    const allBuildings = [...DAY_BUILDINGS, ...NIGHT_BUILDINGS];
    for (const b of allBuildings) {
      if (!autoBuy[b.id]) continue;
      if ((b.reqPrestige ?? 0) > prestigeCount) continue;
      const c = bCost(b);
      const budget = b.phase === 'day' ? light : stars;
      if (budget >= c * 1.1) buy(b);
    }

    phaseTimer -= timeDt;
    if (phaseTimer <= 0) {
      phase = phase === 'day' ? 'night' : 'day';
      phaseTimer = PHASE_DURATION + phaseTimer;
      boostActive = false;
      if (hasShard('void_resonance')) {
        if (phase === 'day') { light += lightPerSec * 30; totalLight += lightPerSec * 30; }
        else                 { stars += starsPerSec * 30; totalStars += starsPerSec * 30; }
      }
    }
    if (boostActive) {
      boostTimer -= timeDt;
      if (boostTimer <= 0) { boostActive = false; boostTimer = 0; boostCooldown = BOOST_COOLDOWN * (hasShard('eclipse_mastery') ? 0.5 : 1); }
    }
    if (boostCooldown > 0) boostCooldown = Math.max(0, boostCooldown - dt);
    saveTimer  += dt;
    eventTimer += dt;
    achCheckCounter += dt;
    if (saveTimer >= 30)  { saveTimer = 0; saveGame(); }
    if (eventTimer >= 20) {
      eventTimer = 0;
      if (phase === 'day'   && Math.random() < 0.5) triggerBirds();
      if (phase === 'night' && Math.random() < 0.5) triggerMeteors();
    }
    if (achCheckCounter >= 5) { achCheckCounter = 0; checkAchievements(); }
  }

  // ── Actions ───────────────────────────────────────────────────────────────
  function clickOrb(e: MouseEvent) {
    const clickMul = hasShard('stellar_click') ? 3 : 1;
    const lyraBonus = unlockedConstellations.includes('lyra') ? 1.25 : 1;
    const gain = (phase === 'day'
      ? Math.max(1, lightPerSec * phaseMul('day'))
      : Math.max(1, starsPerSec * phaseMul('night'))) * clickMul * lyraBonus;
    if (phase === 'day') { light += gain; totalLight += gain; }
    else                 { stars += gain; totalStars += gain; }
    checkAchievements();
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    spawnFloat(`+${fmt(gain)}`, e.clientX - rect.left, e.clientY - rect.top);
  }

  function spawnFloat(text: string, x: number, y: number) {
    const id = ++floatId;
    floats = [...floats, {id, text, x, y}];
    setTimeout(() => { floats = floats.filter(f => f.id !== id); }, 900);
  }

  function boost() {
    if (boostActive || boostCooldown > 0) return;
    boostActive = true;
    boostTimer  = boostMaxTime;
    notify(`${phase === 'day' ? '☀️' : '🌙'} Boost! ×2 for ${boostMaxTime}s`);
  }

  function buy(b: Building) {
    const c = bCost(b);
    if (b.phase === 'day') { if (light < c) return; light -= c; }
    else                   { if (stars < c) return; stars -= c; }
    buildings[b.id] = cnt(b.id) + 1;
    buildings = {...buildings};
    checkAchievements();
  }

  function buyUpgrade(u: Upgrade) {
    if (has(u.id) || light < u.costLight || stars < u.costStars) return;
    light -= u.costLight; stars -= u.costStars;
    upgrades = [...upgrades, u.id];
    notify(`✨ Unlocked: ${u.name}`);
  }

  function buyShardUpgrade(u: ShardUpgrade) {
    if (hasShard(u.id) || eclipseShards < u.cost) return;
    eclipseShards -= u.cost;
    shardUpgrades = [...shardUpgrades, u.id];
    notify(`🌑 Unlocked: ${u.name}`);
    saveGame();
  }

  function prestige() {
    if (!canPrestige) return;
    eclipseShards += shardReward;
    skillPoints   += 2;
    prestigeCount += 1;
    light = stars = totalLight = totalStars = 0;
    const startBuildings: Record<string,number> = hasShard('eternal_dawn')
      ? { solar_prism: 5, lunar_well: 5 } : {};
    buildings = startBuildings; upgrades = [];
    phase = 'day'; phaseTimer = PHASE_DURATION;
    boostActive = false; boostTimer = 0; boostCooldown = 0;
    showPrestige = false;
    notify(`🌑 Eclipse Prestige! +${shardReward} Shards +2 Skill Points`);
    checkAchievements();
    saveGame();
  }

  // ── Void Ascension ────────────────────────────────────────────────────────
  const VOID_UPGRADES = [
    { id:'void_sight',    name:'Void Sight',    desc:'All production ×2.',            cost:5   },
    { id:'void_touch',    name:'Void Touch',    desc:'Click earns ×5.',               cost:10  },
    { id:'void_harvest',  name:'Void Harvest',  desc:'Offline efficiency 100%.',      cost:15  },
    { id:'void_time',     name:'Void Time',     desc:'Phase cycle −30% shorter.',     cost:20  },
    { id:'void_mastery',  name:'Void Mastery',  desc:'Prestige threshold ÷2.',        cost:40  },
    { id:'cosmic_void',   name:'Cosmic Void',   desc:'All production ×10.',           cost:100 },
    { id:'void_infinity', name:'Void Infinity', desc:'All production ×100.',          cost:500 },
  ];
  const canAscend = $derived(prestigeCount >= 5);
  const ascendReward = $derived(Math.max(1, Math.floor(Math.sqrt(prestigeCount * Math.max(1, eclipseShards) / 5))));

  function voidAscend() {
    if (!canAscend) return;
    voidCrystals   += ascendReward;
    skillPoints    += 10;
    ascensionCount += 1;
    // Full reset except void/skill/artifact permanents
    light = stars = totalLight = totalStars = eclipseShards = 0;
    prestigeCount = 0;
    buildings = {}; upgrades = []; shardUpgrades = [];
    phase = 'day'; phaseTimer = PHASE_DURATION;
    boostActive = false; boostTimer = 0; boostCooldown = 0;
    showPrestige = false;
    notify(`✨ Void Ascension! +${ascendReward} Void Crystals`);
    checkAchievements();
    saveGame();
  }

  function buyVoidUpgrade(u: {id:string;cost:number}) {
    if (hasVoid(u.id) || voidCrystals < u.cost) return;
    voidCrystals -= u.cost;
    voidUpgrades = [...voidUpgrades, u.id];
    notify(`✨ Void upgrade: ${u.id.replace(/_/g,' ')}`);
    saveGame();
  }

  // ── Skill Tree ────────────────────────────────────────────────────────────
  const SKILL_NODES = [
    { id:'sol_1', name:'Solar Attunement', desc:'+25% day production.',  cost:1, path:'solar', requires:null as string|null   },
    { id:'sol_2', name:'Dawn Mastery',     desc:'+50% day production.',  cost:2, path:'solar', requires:'sol_1' as string|null},
    { id:'sol_3', name:'Sunfire Core',     desc:'Day buildings ×3.',     cost:4, path:'solar', requires:'sol_2' as string|null},
    { id:'sol_4', name:'Solar Apex',       desc:'Day buildings ×10.',    cost:8, path:'solar', requires:'sol_3' as string|null},
    { id:'lun_1', name:'Lunar Attunement', desc:'+25% night production.',cost:1, path:'lunar', requires:null as string|null   },
    { id:'lun_2', name:'Moon Mastery',     desc:'+50% night production.',cost:2, path:'lunar', requires:'lun_1' as string|null},
    { id:'lun_3', name:'Starfire Core',    desc:'Night buildings ×3.',   cost:4, path:'lunar', requires:'lun_2' as string|null},
    { id:'lun_4', name:'Lunar Apex',       desc:'Night buildings ×10.',  cost:8, path:'lunar', requires:'lun_3' as string|null},
    { id:'ecl_1', name:'Eclipse Touch',    desc:'+25% all production.',  cost:2, path:'eclipse',requires:null as string|null  },
    { id:'ecl_2', name:'Void Sense',       desc:'Shards give +5% each.', cost:3, path:'eclipse',requires:'ecl_1' as string|null},
    { id:'ecl_3', name:'Eclipse Harmony',  desc:'All buildings ×2.',     cost:5, path:'eclipse',requires:'ecl_2' as string|null},
    { id:'ecl_4', name:'Cosmic Balance',   desc:'All buildings ×5.',     cost:10,path:'eclipse',requires:'ecl_3' as string|null},
  ];

  function buySkill(node: typeof SKILL_NODES[0]) {
    if (hasSkill(node.id)) return;
    if (node.requires && !hasSkill(node.requires)) return;
    if (skillPoints < node.cost) return;
    skillPoints -= node.cost;
    skillTree = [...skillTree, node.id];
    notify(`🌟 Skill: ${node.name}`);
    saveGame();
  }

  // ── Crafting ──────────────────────────────────────────────────────────────
  const RECIPES = [
    { id:'solar_compass',   name:'Solar Compass',  desc:'Expeditions return 25% faster.',   emoji:'🧭', costLight:50000,   costStars:50000   },
    { id:'moonstone',       name:'Moonstone',      desc:'Constellations need 20% fewer entries.',emoji:'🪨',costLight:0, costStars:100000  },
    { id:'time_crystal',    name:'Time Crystal',   desc:'Phase cycle −15s.',                emoji:'💎', costLight:200000,  costStars:200000  },
    { id:'void_lens',       name:'Void Lens',      desc:'Shards give +5% extra each (stacks with Void Sense).',emoji:'🔮',costLight:500000,costStars:500000},
    { id:'cosmic_key',      name:'Cosmic Key',     desc:'Unlock Tier 9+ buildings 2 prestiges earlier.',emoji:'🗝️',costLight:1000000,costStars:1000000},
  ];

  function craft(r: typeof RECIPES[0]) {
    if (hasArtifact(r.id) || light < r.costLight || stars < r.costStars) return;
    light -= r.costLight; stars -= r.costStars;
    artifacts = [...artifacts, r.id];
    notify(`🔨 Crafted: ${r.name}`);
    checkAchievements();
    saveGame();
  }

  // ── Expeditions ───────────────────────────────────────────────────────────
  // Costs grow 1.5× per prestige and 3× per ascension — always a meaningful spend
  function expCost(type: ExpType) {
    const s = Math.pow(1.5, prestigeCount) * Math.pow(3, ascensionCount);
    return {
      costLight: Math.floor(type.costLight * s),
      costStars:  Math.floor(type.costStars  * s),
    };
  }
  // Reward multiplier grows with prestige so expeditions stay worthwhile
  function expRewardMul() {
    return 1 + prestigeCount * 0.15 + ascensionCount * 1.0;
  }

  function launchExp(type: ExpType) {
    if (expeditions.length >= 3) return;
    const cost = expCost(type);
    if (light < cost.costLight || stars < cost.costStars) return;
    light -= cost.costLight; stars -= cost.costStars;
    const now = Date.now();
    // Reduce duration if Solar Compass artifact is owned
    const durMs = hasArtifact('solar_compass') ? Math.floor(type.durMs * 0.75) : type.durMs;
    expeditions = [...expeditions, { id: ++expId, type: type.id, startTime: now, endTime: now + durMs }];
    saveGame();
  }

  function claimExp(exp: ExpeditionInstance) {
    const type = EXP_TYPES.find(t => t.id === exp.type);
    if (!type) return;
    const durSec = (exp.endTime - exp.startTime) / 1000;
    const mul = expRewardMul();
    const lReward = lightPerSec * durSec * type.rewardFrac * mul;
    const sReward = starsPerSec * durSec * type.rewardFrac * mul;
    light += lReward; totalLight += lReward;
    stars += sReward; totalStars += sReward;
    let msg = `${type.emoji} Expedition! +${fmt(lReward)} Light, +${fmt(sReward)} Stars (×${mul.toFixed(1)})`;
    if (Math.random() < type.shardChance) {
      eclipseShards += 1;
      msg += ' +1 Shard!';
    }
    expeditions = expeditions.filter(e => e.id !== exp.id);
    expeditionsCompleted += 1;
    notify(msg);
    checkAchievements();
    saveGame();
  }

  // ── Achievements ──────────────────────────────────────────────────────────
  function checkAchievements() {
    const ctx: AchCtx = {
      tl: totalLight, ts: totalStars,
      b: buildings,
      pc: prestigeCount,
      ec: expeditionsCompleted,
      offeringCount,
    };
    for (const ach of ACHIEVEMENTS) {
      if (earnedAchievements.includes(ach.id)) continue;
      if (!ach.req(ctx)) continue;
      earnedAchievements = [...earnedAchievements, ach.id];
      if (tab !== 'achievements') newAchievements += 1;
      // Scale resource rewards with current production so they're always meaningful
      if (ach.reward === 'light') {
        const scaled = Math.max(ach.amount, lightPerSec * 300); // at least 5 min production
        light += scaled; totalLight += scaled;
      }
      if (ach.reward === 'stars') {
        const scaled = Math.max(ach.amount, starsPerSec * 300);
        stars += scaled; totalStars += scaled;
      }
      if (ach.reward === 'shards') { eclipseShards += ach.amount; }
      notify(`🏆 Achievement: ${ach.name}`);
    }
  }

  // ── Constellations ────────────────────────────────────────────────────────
  function unlockConstellation(c: Constellation) {
    if (unlockedConstellations.includes(c.id)) return;
    if (journalEntries < c.reqEntries) return;
    if (light < c.reqLight || stars < c.reqStars) return;
    light -= c.reqLight; stars -= c.reqStars;
    unlockedConstellations = [...unlockedConstellations, c.id];
    notify(`✦ Constellation unlocked: ${c.name}! ${c.bonus}`);
    saveGame();
  }

  // ── Daily Offering ────────────────────────────────────────────────────────
  function doDailyOffering() {
    if (!canOffer) return;
    const sacrificeL = light * 0.05;
    const sacrificeS = stars * 0.05;
    light -= sacrificeL; stars -= sacrificeS;
    const shardGain = Math.max(1, Math.floor((prestigeCount + ascensionCount * 5) * 0.5 + 1));
    eclipseShards += shardGain;
    // Burst duration grows: 1h base + 1h per 3 prestiges + 2h per ascension
    const burstHours = 1 + Math.floor(prestigeCount / 3) + ascensionCount * 2;
    const burstSec   = burstHours * 3600;
    light += lightPerSec * burstSec; totalLight += lightPerSec * burstSec;
    stars += starsPerSec * burstSec; totalStars += starsPerSec * burstSec;
    lastDailyOffering = Date.now();
    offeringCount += 1;
    notify(`🌟 Daily Offering! +${shardGain} Shard${shardGain!==1?'s':''} + ${burstHours}h burst`);
    checkAchievements();
    saveGame();
  }

  // ── Events ────────────────────────────────────────────────────────────────
  function triggerMeteors() {
    const count = 2 + Math.floor(Math.random() * 4);
    const shower: Meteor[] = Array.from({length: count}, (_, i) => ({
      id: ++meteorId,
      x:   10 + Math.random() * 70,
      dur: 0.7 + Math.random() * 0.8,
      delay: i * (0.15 + Math.random() * 0.25),
      sz:  1 + Math.random() * 1.2,
      clicked: false,
    }));
    meteors = [...meteors, ...shower];
    setTimeout(() => {
      const ids = new Set(shower.map(m => m.id));
      meteors = meteors.filter(m => !ids.has(m.id));
    }, 3500);
  }

  function triggerBirds() {
    const VANISH_X = 50, VANISH_Y = 30;
    const count = 2 + Math.floor(Math.random() * 3);
    const birds = Array.from({length: count}, (_, i) => {
      const x = 15 + Math.random() * 70;
      const y = 15 + Math.random() * 45;
      return { x, y, sz: 16 + Math.random() * 12, dur: 2.5 + Math.random() * 2, del: i * 0.3,
        dx: (VANISH_X - x) * 0.85, dy: (VANISH_Y - y) * 0.85 };
    });
    const flock = { id: ++birdFlockId, birds };
    birdFlocks = [...birdFlocks, flock];
    const maxDur = Math.max(...birds.map(b => b.dur + b.del)) * 1000 + 200;
    setTimeout(() => { birdFlocks = birdFlocks.filter(f => f.id !== flock.id); }, maxDur);
  }

  function clickMeteor(m: Meteor, e: MouseEvent) {
    if (m.clicked) return;
    const reward = Math.max(5, Math.floor(Math.max(stars, 1) * 0.02));
    stars += reward; totalStars += reward;
    meteors = meteors.map(x => x.id === m.id ? {...x, clicked: true} : x);
    const root = (e.currentTarget as HTMLElement).closest('.game-root')!.getBoundingClientRect();
    spawnFloat(`⭐+${fmt(reward)}`, e.clientX - root.left, e.clientY - root.top);
    setTimeout(() => { meteors = meteors.filter(x => x.id !== m.id); }, 600);
  }

  // ── Save / Load ───────────────────────────────────────────────────────────
  async function saveGame() {
    await api.setSetting('sunmoon_state', JSON.stringify({
      light, stars, eclipseShards, totalLight, totalStars, prestigeCount,
      phase, phaseTimer, buildings, upgrades, shardUpgrades,
      autoBuy,
      expeditions: expeditions.map(e => ({id:e.id,type:e.type,startTime:e.startTime,endTime:e.endTime})),
      expeditionsCompleted,
      earnedAchievements,
      offeringCount,
      unlockedConstellations,
      lastDailyOffering,
      voidCrystals, voidUpgrades, ascensionCount,
      skillPoints, skillTree,
      artifacts,
      lastSaved: Date.now(),
    }));
  }

  async function loadGame() {
    try {
      const s = await api.getSettings();
      const raw = s['sunmoon_state'];
      if (raw) {
        const g = JSON.parse(raw);
        light = g.light ?? 0; stars = g.stars ?? 0;
        eclipseShards = g.eclipseShards ?? 0;
        totalLight = g.totalLight ?? 0; totalStars = g.totalStars ?? 0;
        prestigeCount = g.prestigeCount ?? 0;
        phase = g.phase ?? 'day'; phaseTimer = g.phaseTimer ?? PHASE_DURATION;
        buildings = g.buildings ?? {}; upgrades = g.upgrades ?? []; shardUpgrades = g.shardUpgrades ?? [];
        autoBuy = g.autoBuy ?? {};
        expeditions = g.expeditions ?? [];
        // Restore expId past any saved IDs so new expeditions never collide
        if (expeditions.length > 0) {
          expId = Math.max(...expeditions.map((e: ExpeditionInstance) => e.id));
        }
        expeditionsCompleted = g.expeditionsCompleted ?? 0;
        earnedAchievements = g.earnedAchievements ?? [];
        offeringCount = g.offeringCount ?? 0;
        unlockedConstellations = g.unlockedConstellations ?? [];
        lastDailyOffering = g.lastDailyOffering ?? 0;
        voidCrystals   = g.voidCrystals   ?? 0;
        voidUpgrades   = g.voidUpgrades   ?? [];
        ascensionCount = g.ascensionCount ?? 0;
        skillPoints    = g.skillPoints    ?? 0;
        skillTree      = g.skillTree      ?? [];
        artifacts      = g.artifacts      ?? [];
        if (g.lastSaved) {
          const elapsed = Math.max(0, Math.min((Date.now() - g.lastSaved) / 1000, OFFLINE_CAP));
          if (elapsed > 5) {
            // Compute offline production without calling tick() — avoids phase timer going negative
            const lGain = lightPerSec * elapsed;
            const sGain = starsPerSec * elapsed;
            light += lGain; totalLight += lGain;
            stars += sGain; totalStars += sGain;
            // Advance phase correctly: how many full cycles passed
            const cycles = Math.floor(elapsed / PHASE_DURATION);
            if (cycles % 2 === 1) phase = phase === 'day' ? 'night' : 'day';
            phaseTimer = Math.max(1, PHASE_DURATION - (elapsed % PHASE_DURATION));
            notify(`🌠 Back! +${fmt(lGain)} Light, +${fmt(sGain)} Stars`);
          }
        }
      }
      // load journal entries
      try {
        const stats = await api.getStats();
        journalEntries = (stats as any).totalEntries ?? (stats as any).entryCount ?? 0;
      } catch {}
    } catch {}
    loaded = true;
  }

  function notify(msg: string) {
    notification = msg;
    clearTimeout(notifTimeout);
    notifTimeout = setTimeout(() => { notification = ''; }, 3500);
  }

  function fmt(n: number): string {
    if (n >= 1e12) return (n/1e12).toFixed(2)+'T';
    if (n >= 1e9)  return (n/1e9).toFixed(2)+'B';
    if (n >= 1e6)  return (n/1e6).toFixed(2)+'M';
    if (n >= 1e3)  return (n/1e3).toFixed(2)+'K';
    return Math.floor(n).toString();
  }
  function fmtDec(n: number): string {
    if (n >= 1e6) return (n/1e6).toFixed(1)+'M/s';
    if (n >= 1e3) return (n/1e3).toFixed(1)+'K/s';
    return n.toFixed(1)+'/s';
  }
  function fmtDur(ms: number): string {
    const s = Math.floor(ms / 1000);
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const sec = s % 60;
    if (h > 0) return `${h}h ${m}m`;
    if (m > 0) return `${m}m ${sec}s`;
    return `${sec}s`;
  }

  onMount(async () => {
    await loadGame();
    tickInterval = setInterval(() => tick(1), 1000);
  });
  onDestroy(() => { clearInterval(tickInterval); saveGame(); });

  const phasePct = $derived((phaseTimer / PHASE_DURATION) * 100);
  const boostPct = $derived(boostActive ? (boostTimer / boostMaxTime) * 100 : 0);

  function orbData(i: number, total: number) {
    const ring  = i % 3;
    const speed = 2.2 + (i % 5) * 0.55;
    const radius = ring === 0 ? 26 : ring === 1 ? 54 : 78;
    const sz    = 5;
    const baseAngle = (360 / Math.max(total, 1)) * i;
    const delay = -(speed * baseAngle / 360);
    return { speed, radius, sz, delay };
  }

  function toggleAutoBuy(id: string) {
    autoBuy = { ...autoBuy, [id]: autoBuy[id] ? 0 : 1 };
  }

  function offerCountdown(): string {
    if (canOffer) return '';
    const remaining = 24*60*60*1000 - (Date.now() - lastDailyOffering);
    return fmtDur(Math.max(0, remaining));
  }
</script>

<div class="game-root" class:day={phase === 'day'} class:night={phase === 'night'}>

  <!-- ── Day: birds ────────────────────────────────────────────────────────── -->
  {#if phase === 'day'}
    <div class="bg-layer" aria-hidden="true">
      {#each birdFlocks as flock (flock.id)}
        {#each flock.birds as b, bi}
          <div class="bird-instance" style="
            left:{b.x}%; top:{b.y}%;
            --dx:{b.dx.toFixed(1)}%; --dy:{b.dy.toFixed(1)}%;
            animation-duration:{b.dur}s;
            animation-delay:{b.del}s;
          ">
            <svg width="{b.sz * 2.2}" height="{b.sz}" viewBox="0 0 44 18">
              <path d="M0,11 Q8,2 16,9 Q20,5 24,9 Q32,2 40,11"
                stroke="rgba(255,255,255,0.82)" stroke-width="2" stroke-linecap="round" fill="none"
                class="wing-path" style="animation-duration:{(0.25 + bi*0.05).toFixed(2)}s"/>
            </svg>
          </div>
        {/each}
      {/each}
    </div>
  {/if}

  <!-- ── Night: stars + meteors ────────────────────────────────────────────── -->
  {#if phase === 'night'}
    <div class="bg-layer stars-bg" aria-hidden="false">
      {#each Array(55) as _, i}
        <div class="star-dot" style="
          left:{(i*73+7)%100}%; top:{(i*47+13)%100}%;
          animation-delay:{(i*0.17)%3}s;
          width:{1+(i%3)}px; height:{1+(i%3)}px; opacity:{0.4+(i%5)*0.12};
        "></div>
      {/each}
      {#each meteors as m (m.id)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="meteor" class:meteor-clicked={m.clicked}
          style="left:{m.x}%; --dur:{m.dur}s; --del:{m.delay}s; --w:{m.sz}px;"
          onclick={(e) => clickMeteor(m, e)}
          title="Click for Stars!"
        ></div>
      {/each}
    </div>
  {/if}

  <!-- ── Float text ─────────────────────────────────────────────────────────── -->
  {#each floats as f (f.id)}
    <div class="float-text-global" style="left:{f.x}px; top:{f.y}px;">{f.text}</div>
  {/each}

  <!-- ── Notification ───────────────────────────────────────────────────────── -->
  {#if notification}
    <div class="notif">{notification}</div>
  {/if}

  <!-- ── Resource bar ───────────────────────────────────────────────────────── -->
  <div class="resource-bar">
    <div class="resource">
      <span class="res-icon">☀️</span>
      <div>
        <div class="res-value">{fmt(light)}</div>
        <div class="res-rate">+{fmtDec(lightPerSec * phaseMul('day'))}</div>
      </div>
      <span class="res-name">Light</span>
    </div>
    <div class="resource">
      <span class="res-icon">⭐</span>
      <div>
        <div class="res-value">{fmt(stars)}</div>
        <div class="res-rate">+{fmtDec(starsPerSec * phaseMul('night'))}</div>
      </div>
      <span class="res-name">Stars</span>
    </div>
    {#if eclipseShards > 0}
      <div class="resource shard">
        <span class="res-icon">🌑</span>
        <div>
          <div class="res-value">{eclipseShards}</div>
          <div class="res-rate">×{(1+eclipseShards*0.02).toFixed(2)}</div>
        </div>
        <span class="res-name">Shards</span>
      </div>
    {/if}
  </div>

  <!-- ── Orb scene ──────────────────────────────────────────────────────────── -->
  <div class="orb-scene">
    <div class="phase-bar-wrap">
      <div class="phase-label">{phase === 'day' ? '☀️ Day' : '🌙 Night'}</div>
      <div class="phase-bar">
        <div class="phase-fill" style="width:{phasePct}%"></div>
      </div>
      <div class="phase-time">{Math.ceil(phaseTimer)}s</div>
    </div>

    <div class="orb-container">
      <button class="orb" class:orb-day={phase==='day'} class:orb-night={phase==='night'} class:orb-boost={boostActive}
        onclick={clickOrb}
        title={phase==='day' ? `+${fmt(Math.max(1,lightPerSec*phaseMul('day')))} Light` : `+${fmt(Math.max(1,starsPerSec*phaseMul('night')))} Stars`}
      >
        {#if phase === 'day'}
          <svg class="orb-svg sun-svg" viewBox="-40 -40 80 80" xmlns="http://www.w3.org/2000/svg">
            <g class="sun-rays">
              {#each Array(12) as _, i}
                <line x1="0" y1="24" x2="0" y2="{30 + (i%2)*5}"
                  stroke="#fef3c7" stroke-width="{i%2===0?2.5:1.8}" stroke-linecap="round"
                  transform="rotate({i*30})" opacity="{i%2===0?0.9:0.6}"/>
              {/each}
            </g>
            <circle cx="0" cy="0" r="22" fill="#fbbf24" opacity="0.25"/>
            <circle cx="0" cy="0" r="18" fill="url(#sg)"/>
            <circle cx="-5" cy="-5" r="5" fill="#fef9c3" opacity="0.35"/>
            <defs>
              <radialGradient id="sg" cx="35%" cy="35%">
                <stop offset="0%"   stop-color="#fef9c3"/>
                <stop offset="55%"  stop-color="#fbbf24"/>
                <stop offset="100%" stop-color="#b45309"/>
              </radialGradient>
            </defs>
          </svg>
        {:else}
          <svg class="orb-svg" viewBox="-40 -40 80 80" xmlns="http://www.w3.org/2000/svg">
            <circle cx="0" cy="0" r="20" fill="url(#mg)"/>
            <circle cx="9" cy="-5" r="16" fill="#030318" opacity="0.82"/>
            <circle cx="-9" cy="-6"  r="4"   fill="#4c566a" opacity="0.45"/>
            <circle cx="-6" cy="-4"  r="4"   fill="none" stroke="#3b4252" stroke-width="1" opacity="0.5"/>
            <circle cx="4"  cy="10"  r="2.8" fill="#4c566a" opacity="0.38"/>
            <circle cx="-3" cy="10"  r="2.8" fill="none" stroke="#3b4252" stroke-width="0.8" opacity="0.4"/>
            <circle cx="-11" cy="7" r="1.8"  fill="#4c566a" opacity="0.3"/>
            <defs>
              <radialGradient id="mg" cx="30%" cy="30%">
                <stop offset="0%"   stop-color="#e0e7ff"/>
                <stop offset="55%"  stop-color="#a5b4fc"/>
                <stop offset="100%" stop-color="#3730a3"/>
              </radialGradient>
            </defs>
          </svg>
        {/if}

        {#if boostActive}
          <div class="orb-ring" style="--pct:{boostPct}%"></div>
          <div class="orb-boost-label">×2</div>
        {/if}

        {#each floats as f (f.id)}
          <div class="float-text" style="left:{f.x}px; top:{f.y}px;">{f.text}</div>
        {/each}
      </button>

      <div class="orbs-layer">
        {#each Array(orbCount) as _, i}
          {@const d = orbData(i, orbCount)}
          <div class="orbit-track"
            style="--r:{d.radius}px; animation-duration:{d.speed}s; animation-delay:{d.delay.toFixed(3)}s;"
          >
            <div class="dot"
              class:dot-day={phase==='day'}
              class:dot-night={phase==='night'}
              style="--sz:{d.sz}px;"
            ></div>
          </div>
        {/each}
      </div>
    </div>

    <button class="boost-btn"
      class:boost-active={boostActive}
      class:boost-cd={boostCooldown > 0 && !boostActive}
      onclick={boost}
      disabled={boostActive || boostCooldown > 0}
    >
      {#if boostActive}⚡ {Math.ceil(boostTimer)}s
      {:else if boostCooldown > 0}⏳ {Math.ceil(boostCooldown)}s
      {:else}⚡ Boost ×2{/if}
    </button>
  </div>

  <!-- ── Daily Offering banner ──────────────────────────────────────────────── -->
  {#if canOffer}
    <div class="offering-banner">
      <span class="offering-icon">🌟</span>
      <div class="offering-text">
        <strong>Daily Offering Available</strong>
        <span>Sacrifice 5% Light+Stars for shards + 1h burst</span>
      </div>
      <button class="offering-btn" onclick={doDailyOffering}>Offer</button>
    </div>
  {:else if lastDailyOffering > 0}
    <div class="offering-banner offering-used">
      <span class="offering-icon">🌙</span>
      <div class="offering-text">
        <strong>Next Offering in</strong>
        <span>{offerCountdown()}</span>
      </div>
    </div>
  {/if}

  <!-- ── Tabs ───────────────────────────────────────────────────────────────── -->
  <div class="tabs">
    <button class="tab-btn" class:active={tab==='build'} onclick={()=>tab='build'}>🏗️ Build</button>
    <button class="tab-btn" class:active={tab==='upgrades'} onclick={()=>tab='upgrades'}>
      ⚡ Upgrades
      {#if UPGRADES.filter(u=>!has(u.id)&&light>=u.costLight&&stars>=u.costStars).length>0}
        <span class="tab-badge"></span>
      {/if}
    </button>
    <button class="tab-btn" class:active={tab==='expeditions'} onclick={()=>tab='expeditions'}>
      🚀 Expeditions
      {#if anyExpComplete}<span class="tab-badge exp-badge"></span>{/if}
    </button>
    <button class="tab-btn" class:active={tab==='achievements'} onclick={()=>{ tab='achievements'; newAchievements=0; }}>
      🏆 Achieve
      {#if newAchievements > 0}<span class="tab-badge ach-badge"></span>{/if}
    </button>
    <button class="tab-btn prestige-tab" class:active={tab==='eclipse'} onclick={()=>{ tab='eclipse'; showPrestige=true; }}>🌑 Eclipse</button>
  </div>

  <!-- ── Content ────────────────────────────────────────────────────────────── -->
  <div class="content">

    {#if tab === 'build'}
      <div class="buildings-grid">
        <div class="col">
          <div class="col-header day-header">☀️ Day Buildings</div>
          {#each DAY_BUILDINGS as b (b.id)}
            {@const locked = (b.reqPrestige ?? 0) > prestigeCount}
            {#if !locked || cnt(b.id) > 0}
              {@const c=bCost(b)} {@const n=cnt(b.id)} {@const r=rate(b)}
              <div class="building-card" class:affordable={light>=c && !locked} class:day-card={true} class:locked>
                {#if locked}
                  <div class="bc-locked">🔒 Requires {b.reqPrestige} prestiges</div>
                {:else}
                  <button class="bc-main" onclick={()=>buy(b)} disabled={light<c}>
                    <div class="bc-top">
                      <span class="bc-emoji">{b.emoji}</span>
                      <div class="bc-info"><div class="bc-name">{b.name}</div><div class="bc-desc">{b.desc}</div></div>
                      <div class="bc-count">{n}</div>
                    </div>
                    <div class="bc-bottom">
                      <span class="bc-cost">☀️ {fmt(c)}</span>
                      {#if n>0}<span class="bc-rate">+{fmtDec(r)}</span>{/if}
                    </div>
                  </button>
                  <button class="auto-btn" class:auto-on={!!autoBuy[b.id]} onclick={()=>toggleAutoBuy(b.id)}>
                    {autoBuy[b.id] ? 'AUTO' : 'OFF'}
                  </button>
                {/if}
              </div>
            {:else}
              <div class="building-card locked bc-next-hint">🔒 {b.name} — unlocks at {b.reqPrestige} prestiges</div>
            {/if}
          {/each}
        </div>
        <div class="col">
          <div class="col-header night-header">🌙 Night Buildings</div>
          {#each NIGHT_BUILDINGS as b (b.id)}
            {@const locked = (b.reqPrestige ?? 0) > prestigeCount}
            {#if !locked || cnt(b.id) > 0}
              {@const c=bCost(b)} {@const n=cnt(b.id)} {@const r=rate(b)}
              <div class="building-card" class:affordable={stars>=c && !locked} class:night-card={true} class:locked>
                {#if locked}
                  <div class="bc-locked">🔒 Requires {b.reqPrestige} prestiges</div>
                {:else}
                  <button class="bc-main" onclick={()=>buy(b)} disabled={stars<c}>
                    <div class="bc-top">
                      <span class="bc-emoji">{b.emoji}</span>
                      <div class="bc-info"><div class="bc-name">{b.name}</div><div class="bc-desc">{b.desc}</div></div>
                      <div class="bc-count">{n}</div>
                    </div>
                    <div class="bc-bottom">
                      <span class="bc-cost">⭐ {fmt(c)}</span>
                      {#if n>0}<span class="bc-rate">+{fmtDec(r)}</span>{/if}
                    </div>
                  </button>
                  <button class="auto-btn" class:auto-on={!!autoBuy[b.id]} onclick={()=>toggleAutoBuy(b.id)}>
                    {autoBuy[b.id] ? 'AUTO' : 'OFF'}
                  </button>
                {/if}
              </div>
            {:else}
              <div class="building-card locked bc-next-hint">🔒 {b.name} — unlocks at {b.reqPrestige} prestiges</div>
            {/if}
          {/each}
        </div>
      </div>

    {:else if tab === 'upgrades'}
      <div class="upgrades-grid">
        {#each UPGRADES as u (u.id)}
          {@const bought=has(u.id)} {@const canBuy=!bought&&light>=u.costLight&&stars>=u.costStars}
          <button class="upgrade-card" class:bought class:can-buy={canBuy}
            onclick={()=>buyUpgrade(u)} disabled={bought||!canBuy}>
            <div class="uc-name">{u.name}</div>
            <div class="uc-desc">{u.desc}</div>
            <div class="uc-cost">
              {#if bought}<span class="bought-label">✓ Owned</span>
              {:else}
                {#if u.costLight>0}<span>☀️ {fmt(u.costLight)}</span>{/if}
                {#if u.costStars>0}<span>⭐ {fmt(u.costStars)}</span>{/if}
              {/if}
            </div>
          </button>
        {/each}
      </div>

    {:else if tab === 'expeditions'}
      <div class="exp-screen">
        <div class="exp-section">
          <div class="exp-section-title">Active Missions ({expeditions.length}/3)</div>
          {#if expeditions.length === 0}
            <div class="exp-empty">No active missions. Launch one below.</div>
          {:else}
            <div class="exp-active-list">
              {#each expeditions as exp (exp.id)}
                {@const type = EXP_TYPES.find(t=>t.id===exp.type)!}
                {@const elapsed = nowTick - exp.startTime}
                {@const total = exp.endTime - exp.startTime}
                {@const pct = Math.min(100, (elapsed / total) * 100)}
                {@const done = nowTick >= exp.endTime}
                {@const eta = Math.max(0, Math.ceil((exp.endTime - nowTick) / 1000))}
                <div class="exp-card" class:complete={done}>
                  <div class="exp-card-top">
                    <span class="exp-probe">{type.emoji}</span>
                    <div class="exp-card-info">
                      <div class="exp-card-name">{type.name}</div>
                      <div class="exp-card-eta">{done ? '✓ Complete!' : `ETA: ${eta}s`}</div>
                    </div>
                    <button class="exp-claim-btn" onclick={()=>claimExp(exp)} disabled={!done}>
                      Claim
                    </button>
                  </div>
                  <div class="exp-progress-bar">
                    <div class="exp-progress-fill" style="width:{pct}%"></div>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>

        <div class="exp-section">
          <div class="exp-section-title">Launch Mission</div>
          <div class="exp-launch-grid">
            {#each EXP_TYPES as type (type.id)}
              {@const cost = expCost(type)}
              {@const alreadyActive = expeditions.some(e=>e.type===type.id)}
              {@const canAfford = light >= cost.costLight && stars >= cost.costStars}
              {@const canLaunch = expeditions.length < 3 && canAfford && !alreadyActive}
              {@const rewardMul = expRewardMul()}
              {@const actualDurMs = hasArtifact('solar_compass') ? Math.floor(type.durMs*0.75) : type.durMs}
              <div class="exp-launch-card">
                <div class="exp-launch-emoji">{type.emoji}</div>
                <div class="exp-launch-name">{type.name}</div>
                <div class="exp-launch-dur">{fmtDur(actualDurMs)}</div>
                <div class="exp-launch-costs">
                  {#if cost.costLight>0}<span>☀️ {fmt(cost.costLight)}</span>{/if}
                  {#if cost.costStars>0}<span>⭐ {fmt(cost.costStars)}</span>{/if}
                </div>
                <div class="exp-reward-hint">
                  ~{fmt(lightPerSec * (actualDurMs/1000) * type.rewardFrac * rewardMul)} L
                  + {fmt(starsPerSec * (actualDurMs/1000) * type.rewardFrac * rewardMul)} S
                  {#if rewardMul > 1}<span style="color:#fbbf24;">(×{rewardMul.toFixed(1)})</span>{/if}
                </div>
                {#if type.shardChance > 0}
                  <div class="exp-shard-chance">🌑 {Math.round(type.shardChance*100)}% shard</div>
                {/if}
                <button class="exp-launch-btn" onclick={()=>launchExp(type)} disabled={!canLaunch}>
                  {alreadyActive ? 'Active' : expeditions.length >= 3 ? 'Full' : !canAfford ? 'Need more' : 'Launch'}
                </button>
              </div>
            {/each}
          </div>
        </div>
      </div>

    {:else if tab === 'achievements'}
      <div class="ach-grid">
        {#each ACHIEVEMENTS as ach (ach.id)}
          {@const earned = earnedAchievements.includes(ach.id)}
          <div class="ach-card" class:earned>
            <div class="ach-top">
              <span class="ach-check">{earned ? '✓' : '?'}</span>
              <div>
                <div class="ach-name">{ach.name}</div>
                <div class="ach-desc">{ach.desc}</div>
              </div>
            </div>
            <div class="ach-reward">
              {ach.reward === 'light' ? '☀️' : ach.reward === 'stars' ? '⭐' : '🌑'} +{fmt(ach.amount)}
            </div>
          </div>
        {/each}
      </div>

    {:else if tab === 'eclipse'}
      <!-- Shard shop -->
      <div class="shard-shop">
        <div class="shop-header">
          <span class="shop-title">🌑 Shard Shop</span>
          <span class="shard-balance">You have <strong>{eclipseShards}</strong> Eclipse Shards</span>
        </div>
        <div class="shard-grid">
          {#each SHARD_UPGRADES as u (u.id)}
            {@const owned = hasShard(u.id)}
            {@const canBuy = !owned && eclipseShards >= u.cost}
            <button class="shard-card" class:owned class:can-buy={canBuy}
              onclick={() => buyShardUpgrade(u)} disabled={owned || !canBuy}>
              <div class="sc-name">{u.name}</div>
              <div class="sc-desc">{u.desc}</div>
              <div class="sc-cost">
                {#if owned}<span class="sc-owned">✓ Owned</span>
                {:else}<span>🌑 {u.cost} shard{u.cost!==1?'s':''}</span>
                {/if}
              </div>
            </button>
          {/each}
        </div>
      </div>

      <!-- Constellations -->
      <div class="constellation-section">
        <div class="constellation-header">✦ Constellations</div>
        <div class="constellation-sub">Journal entries: {journalEntries}</div>
        <div class="constellation-grid">
          {#each CONSTELLATIONS as c (c.id)}
            {@const unlocked = unlockedConstellations.includes(c.id)}
            {@const canUnlock = !unlocked && journalEntries >= c.reqEntries && light >= c.reqLight && stars >= c.reqStars}
            <div class="const-card" class:const-unlocked={unlocked}>
              <div class="const-emoji">{c.emoji}</div>
              <div class="const-name">{c.name}</div>
              <div class="const-bonus">{c.bonus}</div>
              <div class="const-reqs">
                <span>{c.reqEntries} entries ({journalEntries}/{c.reqEntries})</span>
                {#if c.reqLight>0}<span>☀️ {fmt(c.reqLight)}</span>{/if}
                {#if c.reqStars>0}<span>⭐ {fmt(c.reqStars)}</span>{/if}
              </div>
              {#if unlocked}
                <div class="const-owned-label">✓ Unlocked</div>
              {:else}
                <button class="const-unlock-btn" onclick={()=>unlockConstellation(c)} disabled={!canUnlock}>
                  Unlock
                </button>
              {/if}
            </div>
          {/each}
        </div>
      </div>

      <!-- Prestige -->
      <div class="prestige-panel">
        <div class="prestige-title">⚡ Eclipse Prestige</div>
        <p class="prestige-desc">Reset Light, Stars, buildings and upgrades. Earn <strong>{shardReward} Eclipse Shard{shardReward!==1?'s':''}</strong>  + <strong>2 Skill Points</strong>.<br>Shard upgrades, Eclipse Shards, Skill Tree, Artifacts and Void Crystals persist.</p>
        <div class="prestige-req">Requires {fmt(prestigeThreshold)} total. Current: {fmt(totalLight+totalStars)}</div>
        <div class="prestige-actions">
          <button class="prestige-btn" onclick={prestige} disabled={!canPrestige}>
            {canPrestige ? `Prestige (+${shardReward} shards)` : `Need ${fmt(prestigeThreshold)}`}
          </button>
        </div>
      </div>

      <!-- Void Ascension -->
      {#if canAscend || ascensionCount > 0}
        <div class="void-panel">
          <div class="void-title">🌌 Void Ascension</div>
          <p class="void-desc">
            Ultimate reset. Resets <em>everything</em> including Shards and Prestige count.<br>
            Keeps: Void Crystals, Void Upgrades, Skill Tree, Artifacts.<br>
            Reward: <strong>{ascendReward} Void Crystal{ascendReward!==1?'s':''}</strong> + 10 Skill Points.
          </p>
          {#if !canAscend}
            <div class="prestige-req">Requires 5+ prestiges (current: {prestigeCount})</div>
          {/if}
          <div style="display:flex;gap:8px;margin-top:10px;flex-wrap:wrap;align-items:center;">
            <span style="font-size:12px;color:rgba(255,255,255,0.5);">
              💠 {voidCrystals} Void Crystals | {ascensionCount} Ascension{ascensionCount!==1?'s':''}
            </span>
            <button class="void-btn" onclick={voidAscend} disabled={!canAscend}>
              {canAscend ? `Ascend (+${ascendReward} crystals)` : 'Need 5 prestiges'}
            </button>
          </div>
        </div>

        <!-- Void Upgrade Shop -->
        {#if voidCrystals > 0 || voidUpgrades.length > 0}
          <div class="void-shop">
            <div class="shop-header">
              <span style="font-size:13px;font-weight:700;color:#a78bfa;">💠 Void Upgrades</span>
              <span style="font-size:12px;color:rgba(255,255,255,0.4);">{voidCrystals} crystals</span>
            </div>
            <div class="shard-grid">
              {#each VOID_UPGRADES as u (u.id)}
                {@const owned = hasVoid(u.id)}
                {@const canBuy = !owned && voidCrystals >= u.cost}
                <button class="shard-card" class:owned class:can-buy={canBuy}
                  onclick={() => buyVoidUpgrade(u)} disabled={owned||!canBuy}>
                  <div class="sc-name">{u.name}</div>
                  <div class="sc-desc">{u.desc}</div>
                  <div class="sc-cost">{owned ? '✓ Owned' : `💠 ${u.cost}`}</div>
                </button>
              {/each}
            </div>
          </div>
        {/if}
      {/if}

      <!-- Skill Tree -->
      <div class="skill-section">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;">
          <span style="font-size:13px;font-weight:700;color:#fbbf24;">🌟 Skill Tree</span>
          <span style="font-size:12px;color:rgba(255,255,255,0.5);">{skillPoints} point{skillPoints!==1?'s':''} available</span>
        </div>
        {#each ['solar','lunar','eclipse'] as path}
          <div class="skill-path">
            <div class="skill-path-label">
              {path === 'solar' ? '☀️ Solar' : path === 'lunar' ? '🌙 Lunar' : '🌑 Eclipse'} Path
            </div>
            <div class="skill-row">
              {#each SKILL_NODES.filter(n => n.path === path) as node (node.id)}
                {@const owned = hasSkill(node.id)}
                {@const prereqMet = !node.requires || hasSkill(node.requires)}
                {@const canBuy = !owned && prereqMet && skillPoints >= node.cost}
                <button class="skill-node" class:owned class:can-buy={canBuy} class:locked={!prereqMet}
                  onclick={() => buySkill(node)} disabled={owned || !canBuy || !prereqMet}
                  title={node.desc}>
                  <div class="skill-name">{node.name}</div>
                  <div class="skill-cost">{owned ? '✓' : !prereqMet ? '🔒' : `★${node.cost}`}</div>
                </button>
              {/each}
            </div>
          </div>
        {/each}
      </div>

      <!-- Crafting -->
      <div class="craft-section">
        <div style="font-size:13px;font-weight:700;color:#f59e0b;margin-bottom:10px;">🔨 Crafting</div>
        <div class="shard-grid">
          {#each RECIPES as r (r.id)}
            {@const owned = hasArtifact(r.id)}
            {@const canBuy = !owned && light >= r.costLight && stars >= r.costStars}
            <button class="shard-card" class:owned class:can-buy={canBuy}
              onclick={() => craft(r)} disabled={owned || !canBuy}>
              <div class="sc-name">{r.emoji} {r.name}</div>
              <div class="sc-desc">{r.desc}</div>
              <div class="sc-cost">
                {#if owned}<span class="sc-owned">✓ Crafted</span>
                {:else}
                  {#if r.costLight>0}<span>☀️ {fmt(r.costLight)}</span>{/if}
                  {#if r.costStars>0}<span>⭐ {fmt(r.costStars)}</span>{/if}
                {/if}
              </div>
            </button>
          {/each}
        </div>
      </div>

    {/if}
  </div>

  <div class="footer-stats">
    <span>Total Light: {fmt(totalLight)}</span>
    <span>Total Stars: {fmt(totalStars)}</span>
    {#if prestigeCount>0}<span>Prestige ×{prestigeCount}</span>{/if}
    {#if ascensionCount>0}<span>Ascension ×{ascensionCount}</span>{/if}
    {#if voidCrystals>0}<span>💠 {voidCrystals}</span>{/if}
  </div>
</div>

<style>
/* ── Root & sky ─────────────────────────────────────────────────────────── */
.game-root {
  height: 100%; display: flex; flex-direction: column; overflow: hidden;
  position: relative; font-family: var(--font);
  transition: background 3s ease;
}
.game-root.day   { background: linear-gradient(180deg,#1a0535 0%,#2d1b69 20%,#5b21b6 50%,#b45309 78%,#fbbf24 100%); }
.game-root.night { background: linear-gradient(180deg,#000008 0%,#030318 25%,#0a0a40 55%,#1a0535 80%,#2d0a5a 100%); }

/* ── Background layer ───────────────────────────────────────────────────── */
.bg-layer { position:absolute; inset:0; pointer-events:none; z-index:0; overflow:hidden; }
.bg-layer.stars-bg { pointer-events: auto; }

/* ── Birds ──────────────────────────────────────────────────────────────── */
.bird-instance {
  position: absolute; pointer-events: none;
  transform-origin: center center;
  animation: fly-away ease-in forwards;
}
@keyframes fly-away {
  0%   { transform: translate(0, 0) scale(1);    opacity: 0.85; }
  15%  { opacity: 0.9; }
  100% { transform: translate(var(--dx), var(--dy)) scale(0.04); opacity: 0; }
}
.wing-path { animation: flap ease-in-out infinite alternate; transform-origin: 22px 9px; }
@keyframes flap {
  from { d: path("M0,11 Q8,2 16,9 Q20,5 24,9 Q32,2 40,11"); }
  to   { d: path("M0,7  Q8,14 16,9 Q20,13 24,9 Q32,14 40,7"); }
}

/* ── Stars background ───────────────────────────────────────────────────── */
.star-dot {
  position:absolute; background:#fff; border-radius:50%;
  animation: twinkle 3s ease-in-out infinite;
}
@keyframes twinkle { 0%,100%{opacity:0.6;transform:scale(1)} 50%{opacity:1;transform:scale(1.5)} }

/* ── Meteors ────────────────────────────────────────────────────────────── */
.meteor {
  position: absolute; top: -5%; width: var(--w); height: 50px;
  background: linear-gradient(to bottom,rgba(255,255,255,0.95) 0%,rgba(210,230,255,0.7) 35%,rgba(180,210,255,0.2) 70%,transparent 100%);
  border-radius: 1px; transform: rotate(18deg);
  animation: meteor-fall var(--dur) ease-in var(--del) forwards;
  cursor: pointer; pointer-events: auto; z-index: 2; border: none;
  padding: 0 10px; box-sizing: content-box; margin-left: -10px;
  filter: drop-shadow(0 0 2px rgba(200,230,255,0.9)); transition: filter 0.15s;
}
.meteor:hover   { filter: drop-shadow(0 0 8px rgba(200,230,255,1)) brightness(1.5); }
.meteor-clicked { opacity:0; pointer-events:none; transition:opacity 0.3s; }
@keyframes meteor-fall {
  0%   { transform: rotate(18deg) translateY(0) translateX(0);    opacity:0; }
  6%   { opacity:1; }
  88%  { opacity:1; }
  100% { transform: rotate(18deg) translateY(115vh) translateX(-25vw); opacity:0; }
}

/* ── Notification ───────────────────────────────────────────────────────── */
.notif {
  position:absolute; top:12px; left:50%; transform:translateX(-50%);
  background:rgba(0,0,0,0.7); backdrop-filter:blur(8px);
  border:1px solid rgba(255,255,255,0.15); color:#fff;
  padding:8px 20px; border-radius:99px; font-size:13px; z-index:50;
  animation:fade-in 0.2s ease; white-space:nowrap;
}
@keyframes fade-in { from{opacity:0;transform:translateX(-50%) translateY(-6px)} }

/* ── Resource bar ───────────────────────────────────────────────────────── */
.resource-bar { position:relative; z-index:10; display:flex; gap:10px; padding:10px 16px;
  background:rgba(0,0,0,0.4); backdrop-filter:blur(8px); border-bottom:1px solid rgba(255,255,255,0.08); }
.resource { display:flex; align-items:center; gap:8px; padding:5px 12px;
  background:rgba(255,255,255,0.06); border-radius:99px; border:1px solid rgba(255,255,255,0.1); }
.resource.shard { border-color:rgba(139,92,246,0.4); }
.res-icon  { font-size:16px; }
.res-value { font-size:15px; font-weight:800; color:#fff; line-height:1; }
.res-rate  { font-size:10px; color:rgba(255,255,255,0.5); }
.res-name  { font-size:11px; color:rgba(255,255,255,0.45); margin-left:2px; }

/* ── Orb scene ──────────────────────────────────────────────────────────── */
.orb-scene { position:relative; z-index:10; display:flex; flex-direction:column;
  align-items:center; padding:16px 0 12px; gap:10px; }
.phase-bar-wrap { display:flex; align-items:center; gap:10px; width:260px; }
.phase-label { font-size:12px; color:rgba(255,255,255,0.7); min-width:58px; }
.phase-bar { flex:1; height:4px; background:rgba(255,255,255,0.15); border-radius:2px; overflow:hidden; }
.phase-fill { height:100%; border-radius:2px; transition:width 1s linear; }
.day   .phase-fill { background:linear-gradient(90deg,#f59e0b,#fcd34d); }
.night .phase-fill { background:linear-gradient(90deg,#818cf8,#c4b5fd); }
.phase-time { font-size:12px; color:rgba(255,255,255,0.4); min-width:28px; text-align:right; }

/* ── Orb container ──────────────────────────────────────────────────────── */
.orb-container { position:relative; width:200px; height:200px; display:flex; align-items:center; justify-content:center; }

/* ── Main orb button ────────────────────────────────────────────────────── */
.orb {
  position:relative; z-index:5; width:116px; height:116px;
  border-radius:50%; border:none; cursor:pointer;
  display:flex; align-items:center; justify-content:center;
  transition:transform 200ms ease,box-shadow 200ms ease;
  background:transparent; overflow:visible;
}
.orb:hover  { transform:scale(1.06); }
.orb:active { transform:scale(0.96); }
.orb-day   { background:radial-gradient(circle at 35% 35%,#fef3c7,#f59e0b 50%,#d97706);
  box-shadow:0 0 40px 14px rgba(251,191,36,0.55),0 0 90px 35px rgba(245,158,11,0.28);
  animation:orb-pulse-day 4s ease-in-out infinite; }
.orb-night { background:radial-gradient(circle at 35% 35%,#e0e7ff,#818cf8 50%,#4338ca);
  box-shadow:0 0 40px 14px rgba(129,140,248,0.55),0 0 90px 35px rgba(67,56,202,0.28);
  animation:orb-pulse-night 4s ease-in-out infinite; }
.orb-boost { animation:orb-boost-anim 0.5s ease-in-out infinite alternate !important; }
@keyframes orb-pulse-day {
  0%,100%{box-shadow:0 0 40px 14px rgba(251,191,36,.55),0 0 90px 35px rgba(245,158,11,.28)}
  50%    {box-shadow:0 0 60px 22px rgba(251,191,36,.75),0 0 130px 55px rgba(245,158,11,.4)}
}
@keyframes orb-pulse-night {
  0%,100%{box-shadow:0 0 40px 14px rgba(129,140,248,.55),0 0 90px 35px rgba(67,56,202,.28)}
  50%    {box-shadow:0 0 60px 22px rgba(129,140,248,.75),0 0 130px 55px rgba(67,56,202,.4)}
}
@keyframes orb-boost-anim {
  from{box-shadow:0 0 60px 22px rgba(251,191,36,.9),0 0 130px 55px rgba(245,158,11,.55);transform:scale(1.02)}
  to  {box-shadow:0 0 90px 32px rgba(251,191,36,1.0),0 0 180px 80px rgba(245,158,11,.75);transform:scale(1.1)}
}
.orb-svg { width:80px; height:80px; filter:drop-shadow(0 0 8px rgba(255,255,255,0.4)); }
.sun-svg .sun-rays { animation:spin-slow 12s linear infinite; transform-origin:0 0; }
@keyframes spin-slow { from{transform:rotate(0deg)} to{transform:rotate(360deg)} }
.orb-ring {
  position:absolute; inset:-7px; border-radius:50%;
  background:conic-gradient(rgba(255,255,255,0.8) var(--pct),transparent var(--pct)) border-box;
  border:3px solid transparent;
  -webkit-mask:linear-gradient(#fff 0 0) padding-box,linear-gradient(#fff 0 0);
  mask:linear-gradient(#fff 0 0) padding-box,linear-gradient(#fff 0 0);
  -webkit-mask-composite:xor; mask-composite:exclude;
}
.orb-boost-label { position:absolute; bottom:10px; font-size:14px; font-weight:800; color:#fff; text-shadow:0 0 12px rgba(255,255,255,0.9); }

/* ── Orbiting dots ──────────────────────────────────────────────────────── */
.orbs-layer { position:absolute; inset:0; pointer-events:none; display:flex; align-items:center; justify-content:center; z-index:10; }
.orbit-track { position:absolute; top:50%; left:50%; width:0; height:0; animation:orbit2d linear infinite; pointer-events:none; }
@keyframes orbit2d { from{transform:rotate(0deg) translateX(var(--r))} to{transform:rotate(360deg) translateX(var(--r))} }
.dot { position:absolute; width:var(--sz); height:var(--sz); border-radius:50%; top:calc(-1 * var(--sz) / 2); left:calc(-1 * var(--sz) / 2); }
.dot.dot-day, .dot.dot-night { background:#ffffff; box-shadow:0 0 5px 3px rgba(255,255,255,0.8),0 0 10px 5px rgba(255,255,255,0.3); }

/* ── Float texts ────────────────────────────────────────────────────────── */
.float-text, .float-text-global {
  position:absolute; pointer-events:none; font-size:14px; font-weight:800; color:#fff;
  text-shadow:0 0 8px rgba(255,255,255,0.8); white-space:nowrap;
  transform:translateX(-50%); animation:float-up 0.9s ease-out forwards; z-index:60;
}
.float-text-global { z-index:80; }
@keyframes float-up { 0%{opacity:1;transform:translateX(-50%) translateY(0)} 100%{opacity:0;transform:translateX(-50%) translateY(-65px)} }

/* ── Boost button ───────────────────────────────────────────────────────── */
.boost-btn { padding:7px 20px; border-radius:99px; border:1px solid rgba(255,255,255,0.2);
  background:rgba(255,255,255,0.08); color:rgba(255,255,255,0.8); font-size:12px;
  font-weight:700; cursor:pointer; transition:all 150ms; font-family:var(--font); }
.boost-btn:hover:not(:disabled){background:rgba(255,255,255,0.16);border-color:rgba(255,255,255,0.4)}
.boost-btn:disabled{opacity:0.4;cursor:default}
.boost-btn.boost-active{background:rgba(251,191,36,0.2);border-color:rgba(251,191,36,0.5);color:#fbbf24}
.night .boost-btn.boost-active{background:rgba(129,140,248,0.2);border-color:rgba(129,140,248,0.5);color:#a5b4fc}

/* ── Daily offering banner ──────────────────────────────────────────────── */
.offering-banner {
  position:relative; z-index:10; display:flex; align-items:center; gap:12px;
  padding:8px 16px; background:linear-gradient(90deg,rgba(234,179,8,0.18),rgba(251,191,36,0.08));
  border-bottom:1px solid rgba(234,179,8,0.3);
}
.offering-banner.offering-used { background:rgba(0,0,0,0.15); border-color:rgba(255,255,255,0.06); }
.offering-icon { font-size:20px; }
.offering-text { flex:1; display:flex; flex-direction:column; gap:1px; }
.offering-text strong { font-size:12px; color:#fcd34d; font-weight:700; }
.offering-text span   { font-size:11px; color:rgba(255,255,255,0.5); }
.offering-btn {
  padding:5px 14px; border-radius:99px; border:1px solid rgba(234,179,8,0.5);
  background:rgba(234,179,8,0.2); color:#fcd34d; font-size:12px; font-weight:700;
  cursor:pointer; font-family:var(--font); transition:all 150ms;
}
.offering-btn:hover { background:rgba(234,179,8,0.35); }

/* ── Tabs ───────────────────────────────────────────────────────────────── */
.tabs { position:relative; z-index:10; display:flex; gap:2px; padding:0 8px;
  border-bottom:1px solid rgba(255,255,255,0.08); background:rgba(0,0,0,0.25); overflow-x:auto; }
.tab-btn { padding:10px 12px; background:none; border:none; border-bottom:2px solid transparent;
  color:rgba(255,255,255,0.5); font-size:12px; font-weight:600; cursor:pointer;
  transition:all 150ms; position:relative; font-family:var(--font); white-space:nowrap; }
.tab-btn:hover { color:rgba(255,255,255,0.8); }
.tab-btn.active { color:#fff; border-bottom-color:#fff; }
.prestige-tab { color:rgba(167,139,250,0.7)!important; }
.tab-badge { position:absolute; top:8px; right:6px; width:7px; height:7px; border-radius:50%; background:#f59e0b; }
.exp-badge { background:#34d399; }
.ach-badge { background:#f472b6; }

/* ── Content ────────────────────────────────────────────────────────────── */
.content { flex:1; overflow-y:auto; padding:16px; position:relative; z-index:10; }
.content::-webkit-scrollbar{width:4px}
.content::-webkit-scrollbar-track{background:transparent}
.content::-webkit-scrollbar-thumb{background:rgba(255,255,255,0.15);border-radius:2px}

/* ── Buildings ──────────────────────────────────────────────────────────── */
.buildings-grid { display:grid; grid-template-columns:1fr 1fr; gap:12px; }
.col { display:flex; flex-direction:column; gap:6px; }
.col-header { font-size:11px; font-weight:700; text-transform:uppercase; letter-spacing:0.8px;
  padding:6px 10px; border-radius:6px; margin-bottom:2px; }
.day-header   { background:rgba(251,191,36,0.15); color:#fbbf24; }
.night-header { background:rgba(129,140,248,0.15); color:#a5b4fc; }
.building-card {
  background:rgba(255,255,255,0.05); border:1px solid rgba(255,255,255,0.08);
  border-radius:10px; overflow:hidden; transition:all 150ms; display:flex; flex-direction:column;
}
.building-card.affordable { border-color:rgba(255,255,255,0.2); background:rgba(255,255,255,0.08); }
.building-card.affordable:hover { background:rgba(255,255,255,0.11); transform:translateY(-1px); }
.day-card.affordable   { border-color:rgba(251,191,36,0.3); }
.night-card.affordable { border-color:rgba(129,140,248,0.3); }
.bc-main { background:none; border:none; cursor:pointer; text-align:left; color:rgba(255,255,255,0.9);
  font-family:var(--font); padding:10px; width:100%; }
.bc-main:disabled { opacity:0.4; cursor:not-allowed; }
.bc-top  { display:flex; align-items:flex-start; gap:8px; margin-bottom:6px; }
.bc-emoji{ font-size:20px; flex-shrink:0; }
.bc-info { flex:1; }
.bc-name { font-size:12px; font-weight:700; }
.bc-desc { font-size:10px; color:rgba(255,255,255,0.4); line-height:1.3; margin-top:1px; }
.bc-count{ font-size:18px; font-weight:800; color:rgba(255,255,255,0.8); min-width:24px; text-align:right; }
.bc-bottom{ display:flex; justify-content:space-between; align-items:center; }
.bc-cost  { font-size:11px; font-weight:600; color:rgba(255,255,255,0.6); }
.bc-rate  { font-size:10px; color:rgba(255,255,255,0.4); }

/* ── Auto-buy toggle ────────────────────────────────────────────────────── */
.auto-btn {
  align-self:flex-end; margin:0 8px 8px auto;
  padding:2px 8px; border-radius:4px; font-size:9px; font-weight:700;
  border:1px solid rgba(255,255,255,0.15); background:rgba(255,255,255,0.05);
  color:rgba(255,255,255,0.35); cursor:pointer; font-family:var(--font); transition:all 150ms;
  letter-spacing:0.5px;
}
.auto-btn.auto-on {
  background:rgba(52,211,153,0.2); border-color:rgba(52,211,153,0.5); color:#34d399;
}
.auto-btn:hover { opacity:0.85; }

/* ── Upgrades ───────────────────────────────────────────────────────────── */
.upgrades-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(180px,1fr)); gap:10px; }
.upgrade-card { background:rgba(255,255,255,0.05); border:1px solid rgba(255,255,255,0.08);
  border-radius:10px; padding:12px; cursor:pointer; transition:all 150ms; text-align:left;
  color:rgba(255,255,255,0.9); font-family:var(--font); display:flex; flex-direction:column; gap:4px; }
.upgrade-card.can-buy { border-color:rgba(251,191,36,0.4); background:rgba(251,191,36,0.08); }
.upgrade-card.can-buy:hover { background:rgba(251,191,36,0.14); transform:translateY(-1px); }
.upgrade-card.bought { border-color:rgba(16,185,129,0.3); background:rgba(16,185,129,0.06); opacity:0.7; cursor:default; }
.upgrade-card:disabled:not(.bought):not(.can-buy){ opacity:0.35; cursor:not-allowed; }
.uc-name { font-size:12px; font-weight:700; }
.uc-desc { font-size:11px; color:rgba(255,255,255,0.4); }
.uc-cost { font-size:11px; color:rgba(255,255,255,0.5); display:flex; gap:8px; margin-top:4px; }
.bought-label { color:#10b981; font-weight:600; }

/* ── Expeditions ────────────────────────────────────────────────────────── */
.exp-screen { display:flex; flex-direction:column; gap:20px; }
.exp-section-title { font-size:13px; font-weight:700; color:rgba(255,255,255,0.7); margin-bottom:10px;
  text-transform:uppercase; letter-spacing:0.6px; }
.exp-empty { font-size:12px; color:rgba(255,255,255,0.3); padding:16px 0; text-align:center; }

.exp-active-list { display:flex; flex-direction:column; gap:10px; }
.exp-card {
  background:rgba(255,255,255,0.05); border:1px solid rgba(255,255,255,0.1);
  border-radius:12px; padding:12px; transition:all 300ms;
}
.exp-card.complete {
  border-color:gold;
  animation:complete-pulse 1s ease-in-out infinite;
}
@keyframes complete-pulse {
  0%,100%{box-shadow:0 0 8px rgba(255,215,0,0.4)}
  50%    {box-shadow:0 0 20px rgba(255,215,0,0.9)}
}
.exp-card-top { display:flex; align-items:center; gap:12px; margin-bottom:10px; }
.exp-probe { font-size:24px; animation:probe-bob 2s ease-in-out infinite; display:inline-block; }
@keyframes probe-bob {
  0%,100%{transform:translateY(0) rotate(-10deg)}
  50%    {transform:translateY(-8px) rotate(10deg)}
}
.exp-card-info { flex:1; }
.exp-card-name { font-size:13px; font-weight:700; color:#fff; }
.exp-card-eta  { font-size:11px; color:rgba(255,255,255,0.5); margin-top:2px; }
.exp-claim-btn {
  padding:6px 14px; border-radius:8px; border:1px solid rgba(52,211,153,0.4);
  background:rgba(52,211,153,0.15); color:#34d399; font-size:12px; font-weight:700;
  cursor:pointer; font-family:var(--font); transition:all 150ms;
}
.exp-claim-btn:disabled { opacity:0.35; cursor:not-allowed; }
.exp-claim-btn:hover:not(:disabled) { background:rgba(52,211,153,0.3); }
.exp-progress-bar { height:4px; background:rgba(255,255,255,0.1); border-radius:2px; overflow:hidden; }
.exp-progress-fill { height:100%; background:linear-gradient(90deg,#818cf8,#34d399); border-radius:2px; transition:width 1s linear; }

.exp-launch-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(140px,1fr)); gap:10px; }
.exp-launch-card {
  background:rgba(255,255,255,0.04); border:1px solid rgba(255,255,255,0.08);
  border-radius:12px; padding:12px; display:flex; flex-direction:column; gap:4px; align-items:flex-start;
}
.exp-launch-emoji { font-size:24px; }
.exp-launch-name  { font-size:12px; font-weight:700; color:#fff; }
.exp-launch-dur   { font-size:10px; color:rgba(255,255,255,0.4); }
.exp-launch-costs { font-size:10px; color:rgba(255,255,255,0.5); display:flex; flex-direction:column; gap:2px; }
.exp-reward-hint  { font-size:10px; color:rgba(255,255,255,0.35); margin-top:2px; }
.exp-shard-chance { font-size:10px; color:#c4b5fd; }
.exp-launch-btn {
  margin-top:6px; padding:5px 12px; border-radius:6px; border:1px solid rgba(129,140,248,0.4);
  background:rgba(129,140,248,0.15); color:#a5b4fc; font-size:11px; font-weight:700;
  cursor:pointer; font-family:var(--font); transition:all 150ms; width:100%;
}
.exp-launch-btn:disabled { opacity:0.35; cursor:not-allowed; }
.exp-launch-btn:hover:not(:disabled) { background:rgba(129,140,248,0.28); }

/* ── Achievements ───────────────────────────────────────────────────────── */
.ach-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(200px,1fr)); gap:10px; }
.ach-card {
  background:rgba(255,255,255,0.04); border:1px solid rgba(255,255,255,0.08);
  border-radius:10px; padding:12px; opacity:0.5; transition:all 150ms;
}
.ach-card.earned { border-color:rgba(52,211,153,0.4); background:rgba(52,211,153,0.07); opacity:1; }
.ach-top { display:flex; align-items:flex-start; gap:10px; margin-bottom:8px; }
.ach-check { font-size:18px; font-weight:800; color:#34d399; min-width:20px; }
.ach-card:not(.earned) .ach-check { color:rgba(255,255,255,0.2); }
.ach-name { font-size:12px; font-weight:700; color:#fff; }
.ach-desc { font-size:11px; color:rgba(255,255,255,0.4); margin-top:2px; }
.ach-reward { font-size:11px; color:rgba(255,255,255,0.5); border-top:1px solid rgba(255,255,255,0.06); padding-top:6px; }

/* ── Shard shop ─────────────────────────────────────────────────────────── */
.shard-shop { background:rgba(139,92,246,0.08); border:1px solid rgba(139,92,246,0.25);
  border-radius:14px; padding:16px; margin-bottom:12px; }
.shop-header { display:flex; align-items:center; justify-content:space-between; margin-bottom:12px; }
.shop-title  { font-size:15px; font-weight:800; color:#c4b5fd; }
.shard-balance { font-size:12px; color:rgba(255,255,255,0.5); }
.shard-balance strong { color:#c4b5fd; }
.shard-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(180px,1fr)); gap:8px; }
.shard-card { background:rgba(255,255,255,0.04); border:1px solid rgba(139,92,246,0.2);
  border-radius:10px; padding:12px; cursor:pointer; transition:all 150ms;
  text-align:left; color:rgba(255,255,255,0.85); font-family:var(--font);
  display:flex; flex-direction:column; gap:4px; }
.shard-card.can-buy { border-color:rgba(139,92,246,0.5); background:rgba(139,92,246,0.12); }
.shard-card.can-buy:hover { background:rgba(139,92,246,0.2); transform:translateY(-1px); }
.shard-card.owned { opacity:0.6; cursor:default; border-color:rgba(16,185,129,0.3); background:rgba(16,185,129,0.05); }
.shard-card:disabled:not(.owned):not(.can-buy) { opacity:0.3; cursor:not-allowed; }
.sc-name { font-size:12px; font-weight:700; color:#ddd6fe; }
.sc-desc { font-size:11px; color:rgba(255,255,255,0.4); line-height:1.4; }
.sc-cost { font-size:11px; color:#a78bfa; margin-top:4px; font-weight:600; }
.sc-owned { color:#10b981; }

/* ── Constellations ─────────────────────────────────────────────────────── */
.constellation-section { margin-bottom:16px; }
.constellation-header { font-size:15px; font-weight:800; color:#e0c9ff; margin-bottom:4px; }
.constellation-sub { font-size:11px; color:rgba(255,255,255,0.4); margin-bottom:10px; }
.constellation-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(160px,1fr)); gap:8px; }
.const-card {
  background:rgba(139,92,246,0.06); border:1px solid rgba(139,92,246,0.18);
  border-radius:10px; padding:12px; display:flex; flex-direction:column; gap:4px;
  opacity:0.65; transition:all 150ms;
}
.const-card.const-unlocked { border-color:rgba(192,132,252,0.5); background:rgba(139,92,246,0.14); opacity:1; }
.const-emoji  { font-size:20px; }
.const-name   { font-size:12px; font-weight:700; color:#ddd6fe; }
.const-bonus  { font-size:11px; color:#a78bfa; }
.const-reqs   { font-size:10px; color:rgba(255,255,255,0.4); display:flex; flex-direction:column; gap:2px; margin-top:2px; }
.const-owned-label { font-size:11px; color:#34d399; font-weight:700; margin-top:4px; }
.const-unlock-btn {
  margin-top:6px; padding:4px 10px; border-radius:6px; border:1px solid rgba(139,92,246,0.4);
  background:rgba(139,92,246,0.15); color:#c4b5fd; font-size:11px; font-weight:700;
  cursor:pointer; font-family:var(--font); transition:all 150ms;
}
.const-unlock-btn:disabled { opacity:0.35; cursor:not-allowed; }
.const-unlock-btn:hover:not(:disabled) { background:rgba(139,92,246,0.28); }

/* ── Prestige ───────────────────────────────────────────────────────────── */
.prestige-panel { background:rgba(139,92,246,0.1); border:1px solid rgba(139,92,246,0.3);
  border-radius:14px; padding:24px; max-width:500px; margin:0 auto; }
.prestige-title { font-size:20px; font-weight:800; color:#c4b5fd; margin-bottom:12px; }
.prestige-desc  { font-size:13px; color:rgba(255,255,255,0.7); line-height:1.6; margin-bottom:12px; }
.prestige-req   { font-size:12px; color:rgba(255,255,255,0.4); margin-bottom:16px; }
.prestige-actions { display:flex; gap:10px; }
.prestige-btn { background:linear-gradient(135deg,#7c3aed,#4338ca); color:#fff; border:none;
  padding:10px 20px; border-radius:8px; font-size:13px; font-weight:700; cursor:pointer;
  transition:all 150ms; font-family:var(--font); }
.prestige-btn:hover:not(:disabled){background:linear-gradient(135deg,#9b59f5,#5b21b6)}
.prestige-btn:disabled{opacity:0.5;cursor:not-allowed}

/* ── Void Ascension ─────────────────────────────────────────────────────── */
.void-panel { background:rgba(99,102,241,0.08); border:1px solid rgba(99,102,241,0.3);
  border-radius:14px; padding:16px; margin-top:12px; }
.void-title { font-size:15px; font-weight:800; color:#a78bfa; margin-bottom:8px; }
.void-desc  { font-size:12px; color:rgba(255,255,255,0.6); line-height:1.6; margin-bottom:8px; }
.void-shop  { background:rgba(99,102,241,0.05); border:1px solid rgba(99,102,241,0.2);
  border-radius:12px; padding:14px; margin-top:10px; }
.void-btn { background:linear-gradient(135deg,#4338ca,#7c3aed); color:#fff; border:none;
  padding:9px 18px; border-radius:8px; font-size:12px; font-weight:700; cursor:pointer;
  font-family:var(--font); transition:all 150ms; }
.void-btn:hover:not(:disabled){filter:brightness(1.15)}
.void-btn:disabled{opacity:0.4;cursor:not-allowed}

/* ── Skill tree ──────────────────────────────────────────────────────────── */
.skill-section { background:rgba(251,191,36,0.05); border:1px solid rgba(251,191,36,0.2);
  border-radius:12px; padding:14px; margin-top:10px; }
.skill-path { margin-bottom:10px; }
.skill-path-label { font-size:11px; font-weight:700; text-transform:uppercase;
  letter-spacing:0.6px; color:rgba(255,255,255,0.4); margin-bottom:6px; }
.skill-row { display:flex; gap:6px; flex-wrap:wrap; }
.skill-node { background:rgba(255,255,255,0.04); border:1px solid rgba(255,255,255,0.1);
  border-radius:8px; padding:8px 10px; cursor:pointer; font-family:var(--font);
  transition:all 150ms; min-width:100px; text-align:center; }
.skill-node.can-buy { border-color:rgba(251,191,36,0.5); background:rgba(251,191,36,0.1); cursor:pointer; }
.skill-node.can-buy:hover { background:rgba(251,191,36,0.18); transform:translateY(-1px); }
.skill-node.owned { border-color:rgba(16,185,129,0.4); background:rgba(16,185,129,0.08); cursor:default; }
.skill-node.locked { opacity:0.3; cursor:not-allowed; }
.skill-node:disabled:not(.owned):not(.can-buy) { opacity:0.3; }
.skill-name { font-size:11px; font-weight:600; color:rgba(255,255,255,0.8); margin-bottom:3px; }
.skill-cost { font-size:11px; color:rgba(255,255,255,0.4); }
.skill-node.can-buy .skill-cost { color:#fbbf24; }
.skill-node.owned .skill-cost { color:#10b981; }

/* ── Crafting ────────────────────────────────────────────────────────────── */
.craft-section { background:rgba(245,158,11,0.05); border:1px solid rgba(245,158,11,0.2);
  border-radius:12px; padding:14px; margin-top:10px; }

/* ── Locked buildings ───────────────────────────────────────────────────── */
.building-card.locked { opacity:0.45; cursor:default; }
.bc-locked { font-size:11px; color:rgba(255,255,255,0.4); padding:8px; text-align:center; }
.bc-next-hint { font-size:11px; color:rgba(255,255,255,0.3); padding:8px 10px; cursor:default; }

/* ── Footer ─────────────────────────────────────────────────────────────── */
.footer-stats { position:relative; z-index:10; display:flex; gap:16px; padding:7px 20px;
  font-size:11px; color:rgba(255,255,255,0.22); background:rgba(0,0,0,0.2);
  border-top:1px solid rgba(255,255,255,0.05); }
</style>
