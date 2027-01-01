/**
 * Where to look in a painting, in pixels of the 744 x 1039 card picture. Portraits are centred on this point.
 * Only cards whose face or subject lies away from the usual spot are listed.
 */
export const FOCUS: Record<string, readonly [number, number]> = {
  "OGN-204": [405, 240], // Seal of Discord
  "SFD-139": [372, 222], // Edge of Night
  "UNL-074": [285, 300], // Frigid Jewel
  "UNL-158": [420, 240], // Shepherd's Heirloom
  "OGN-060": [354, 225], // Mask of Foresight
  "OGN-044": [192, 363], // Clockwork Keeper
  "OGN-091": [438, 318], // Pit Crew
  "OGN-103": [495, 255], // Ravenbloom Student
  "OGN-132": [456, 270], // First Mate
  "OGN-185": [300, 255], // Traveling Merchant
  "OGN-191": [390, 300], // Maddened Marauder
  "OGN-197": [450, 300], // Teemo, Scout
  "OGN-199": [240, 300], // Tideturner
  "OGN-211": [255, 270], // Faithful Manufactor
  "OGN-272": [240, 285], // Recruit (NX)
  "VEN-T04": [240, 285], // Recruit
  "OGN-274": [378, 300], // Sprite
  "RAD-060": [480, 285], // The Empyrean
  "RAD-081": [336, 285], // Elnuk Herd
  "RAD-083": [240, 270], // Stalwart Goatherd
  "RAD-107": [210, 270], // Bedeviling Stranger
  "RAD-119": [435, 270], // Hunting Dog
  "SFD-058": [465, 300], // Ornn, Blacksmith
  "SFD-109": [450, 285], // Akshan, Mischievous
  "SFD-140": [300, 309], // Fizz, Trickster
  "SFD-149": [255, 285], // Ezreal, Prodigy
  "SFD-175": [372, 324], // Undertitan
  "UNL-053": [345, 330], // Scuttle Crab
  "UNL-112": [450, 315], // Irresistible Faefolk
  "UNL-114": [465, 363], // Nidalee, Cat Form
  "UNL-116": [435, 270], // Poppy, Paragon
  "UNL-120": [495, 363], // Rengar, Trophy Hunter
  "UNL-145": [510, 285], // Pyke, Returned
  "UNL-147": [450, 330], // Baron Nashor
  "UNL-150": [435, 315], // Vex, Apathetic
  "UNL-176": [270, 270], // Vi, Peacekeeper
  "UNL-179": [276, 363], // Rift Herald
  "UNL-T02": [495, 270], // Bird
  "UNL-T06": [420, 330], // Reflection
  "VEN-037": [300, 270], // Tomb-Raider Barbara
  "VEN-043": [405, 285], // Steel Paws
  "VEN-058": [330, 300], // Patched Porobot
  "VEN-113": [321, 309], // Kennen, Storm of Shuriken
  "VEN-114": [372, 309], // Kharox
  "VEN-134": [225, 330], // Kayle, Justified
  "VEN-135": [285, 300], // Kennen, Keeper of Balance
};
