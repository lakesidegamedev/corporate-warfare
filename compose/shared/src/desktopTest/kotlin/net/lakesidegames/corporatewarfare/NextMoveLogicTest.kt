package net.lakesidegames.corporatewarfare

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull

/** Pure checks for the v2.2 clarity layer: milestones, deep-link mapping, retired aliases and glossary. */
class NextMoveLogicTest {
    @Test
    fun tutorialHasSixOutcomeMilestones() {
        assertEquals(listOf("company", "week", "margin", "goal", "expand", "rival"), Tutorial.steps.map { it.id })
        assertEquals("openings", Tutorial.steps.first { it.id == "expand" }.page)
        assertEquals("raids", Tutorial.steps.first { it.id == "rival" }.page)
        assertEquals("career", Tutorial.steps.first { it.id == "goal" }.page)
    }

    @Test
    fun everyTutorialAndAdvisorPageResolvesToAPlace() {
        for (step in Tutorial.steps) {
            assertNotNull(placeForTutorialPage(step.page), "tutorial step ${step.id} page ${step.page}")
        }
        assertEquals(Place.Career, placeForTutorialPage("career"))
        assertEquals(Place.Raids, placeForTutorialPage("raids"))
        assertEquals(Place.Openings, placeForTutorialPage("openings"))
        assertEquals(Place.Overview, placeForTutorialPage("divisions"))
        assertEquals(Place.Finance, placeForTutorialPage("finance"))
        assertEquals(Place.Freight, placeForTutorialPage("freight"))
        assertNull(placeForTutorialPage("actions"))
    }

    @Test
    fun retiredPlacesStillResolveAndAreNotInPrimaryNavigation() {
        assertEquals(Place.Overview, retiredPlaceAliases.first { it.first == "Office room" }.second)
        assertEquals(Place.Goods, retiredPlaceAliases.first { it.first == "Old markets page" }.second)
        assertEquals(null, Place.entries.firstOrNull { it.title == "Office room" || it.title == "Old markets page" })
        // The primary core loop the checklist asks for stays directly reachable.
        val primary = Place.entries.filter { !it.secondary }.map { it.title }.toSet()
        for (core in listOf("Map", "Overview", "Plants", "Goods", "Raids", "Finance", "Career")) {
            assertEquals(true, core in primary, "$core stays primary")
        }
    }

    @Test
    fun soundCuesCoverMaterialActionsAndStaySilentWithoutAHost() {
        assertEquals("build", Sound.cueFor("BuildFacility"))
        assertEquals("build", Sound.cueFor("ExpandFacility"))
        assertEquals("cash", Sound.cueFor("PlaceShareOrder"))
        assertEquals("cash", Sound.cueFor("PayDividend"))
        assertEquals(null, Sound.cueFor("SetPrice"))
        Sound.host = null
        Sound.sfx("build")
        Sound.haptic("heavy")
        Sound.feedback("alert", "heavy")
    }

    @Test
    fun glossaryCoversTheTenConfusingTerms() {
        for (term in listOf(
            "division vs plant", "cash vs profit", "load", "room to build", "payback weeks",
            "transfer price", "escrow", "voting control vs ownership", "raid grace", "debt coverage", "arrears",
        )) {
            val text = assertNotNull(Words.about(term), term)
            assertEquals(true, text.length in 15..260, "$term explanation length")
        }
    }
}
