# Do an actor's allies join a fight that a script's SetEnemy made, against a player who did nothing?

Priority: P1
Needs: Tale of Two Wastelands (or Fallout 3) with a save in Underworld, in Carol's Place (UnderworldCarolsPlace), at the point of MS14 where Mister Crowley can be told that Tenpenny made a better offer; or, without it, any New Vegas save and the console; a person at the keyboard; screenshots
Spec: #9329; docs/design/combat-ai.md §10.3; `crates/fnv-game/src/awareness.rs` `Game::scripted_fight`

NVForever now (since #9329): no [hypothesis]. When a script's SetEnemy alone made an
actor's faction the player's enemy (its records, its Aggression, the player's crimes and
hits would all leave the player alone), its allies do not take the fight up and hear no
alarm, until the player hits it. Allies that are the player's enemies themselves (they are
in the faction turned) still join [design]. A teammate of the player's that hits it is
fought by its allies too, as the one who attacked it [design].
The only evidence is a player's word: Mister Crowley, made hostile by `SetEnemy
MisterCrowleyFaction PlayerFaction` (Fallout3.esm INFO 0x0002C874), should fight alone, and
Quinn, an ally by UnderworldResidentFaction who Helps Allies, joined him in NVForever
0.10.1. The same question for StartCombat is question 180 of observer-checks.md.

In the original:

1. Tell Crowley that Tenpenny made a better offer, with Quinn in the room, and stand still
   with no weapon drawn. Does Quinn draw or attack? Note `GetCombatState` or
   `IsInCombat` and `GetCombatTarget` of Quinn (`prid`) every few seconds for 30 s.
2. The same from a reload, hitting Crowley once after he attacks. Does Quinn join then?
3. The same with a companion hired, the player still standing. Whom does Quinn attack once
   the companion shoots Crowley?
4. Without that quest: two actors in one room that are allies (one faction, the second
   Helps Allies and not Cowardly) and neutral to the player. Add the first, made
   Aggressive, to a small faction of its own (`AddToFaction`), then `SetEnemy <that
   faction> PlayerFaction`. Does the second join? Then the same with both in the small
   faction, the second Unaggressive.
5. In 1 or 4, save during the fight and load. Does the ally still stay out?

Report: for each step, who was in combat with whom and when. If allies do join in step 1,
drop `ScriptedFight::Faction` (and answer question 180 with it).
