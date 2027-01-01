// Append only. Indices are saved as individual bits, independent of display order.
pub(super) const COUNT: usize = 26;
pub(super) const TOPICS: [(&str, &str, &str, &str); COUNT] = [
    (
        "Missed meals",
        "Hunger",
        "Check shops first. A staffed market can import at 2 crowns.",
        "Pruefe Ausfaelle vor Importen fuer 2 crowns pro Mahlzeit.",
    ),
    (
        "Unpaid expenses",
        "Schulden",
        "Review income and expenses before building more.",
        "Pruefe offene Rechnungen vor dem naechsten Bau.",
    ),
    (
        "Local food",
        "Ernte",
        "No farm workers. Check roads and available workers.",
        "Hof unbesetzt? Pruefe Strassen und Arbeitskraefte.",
    ),
    (
        "Markets",
        "Markt",
        "Homes need shops. Check the route from farm to market.",
        "Haushalte brauchen Laeden. Pruefe den Weg zum Markt.",
    ),
    (
        "Dwarven halls",
        "Zwergenhalle",
        "Visit a hall underground. Click Surface to return.",
        "Besuche eine Halle. Surface fuehrt nach oben.",
    ),
    (
        "Treehouses",
        "Baumhaus",
        "Visit the treetops. Hold F to descend to the street.",
        "Besuche die Baumkronen. F senkt die Kamera zur Strasse.",
    ),
    (
        "Civic bonuses",
        "Boni",
        "Compare civic styles and local bonuses before building.",
        "Vergleiche Baustile und lokale Boni vor dem Bau.",
    ),
    (
        "Family journals",
        "Tagebuecher",
        "Follow a resident to see how work shapes family life.",
        "Folge einem Bewohner durch Arbeit und Familienleben.",
    ),
    (
        "Frontier",
        "Grenze",
        "Check ruins and patrols before sending a party.",
        "Pruefe Ruinen und Patrouillen vor einer Expedition.",
    ),
    (
        "Council jobs",
        "Aemter",
        "Choose a skilled farmer for the agriculture seat.",
        "Pruefe Laufbahnen vor der Ernennung zum Berater.",
    ),
    (
        "Caravans",
        "Karawanen",
        "Follow a trade trip to check goods sold across the border.",
        "Pruefe die Verkaeufe deiner Karawane im Nachbarland.",
    ),
    (
        "Vacant homes",
        "Wohnland",
        "Check road access and room for a yard.",
        "Pruefe Strassenzugang und Tiefe der Wohngrundstuecke.",
    ),
    (
        "Zone rules",
        "Zonenregeln",
        "Check who can build here. Open admits all communities.",
        "Pruefe Baurechte. Offen erlaubt alle Gruppen.",
    ),
    (
        "Missing road",
        "Strassenanschluss",
        "Reconnect the entrance. Dirt costs 2 crowns per tile.",
        "Eingang verbinden. Erdwege kosten 2 crowns je Feld.",
    ),
    (
        "Jobs and staff",
        "Arbeitsmarkt",
        "Compare job openings with adults seeking work.",
        "Vergleiche freie Stellen und Arbeitssuchende.",
    ),
    (
        "Civic staffing",
        "Personal",
        "Check access and staffing before adding another site.",
        "Pruefe Zugang und Personal vor dem naechsten Bau.",
    ),
    (
        "Bonus potential",
        "Mehr Bonus",
        "Check local conditions and staff mix in Inspect.",
        "Pruefe die Umgebung und das Team in der Ansicht.",
    ),
    (
        "Trade balance",
        "Handelsbilanz",
        "Flax costs exceed coat receipts. Check local demand.",
        "Flachs kostet mehr als Exporte einbringen. Pruefe Bedarf.",
    ),
    (
        "Storage full",
        "Lager voll",
        "Cloth piling up? Check buyers and delivery routes.",
        "Textillager voll. Pruefe Abnehmer und Lieferweg.",
    ),
    (
        "Housing",
        "Wohnungsnot",
        "Families need space. Zone homes near connected jobs.",
        "Familien brauchen Platz. Plane Wohnungen nahe der Arbeit.",
    ),
    (
        "Family heirs",
        "Erbfolge",
        "A deed lists each owner. Look for an adopted heir.",
        "Folge der Urkunde und pruefe den Erbgang der Familie.",
    ),
    (
        "Research",
        "Forschung",
        "Check research and culture for signature buildings.",
        "Pruefe Forschung und Kultur fuer besondere Bauten.",
    ),
    (
        "Living goals",
        "Stadtziele",
        "Check goals after five families settle and a day ends.",
        "Fuenf Haushalte schalten ein Ziel frei. Pruefe den Stand.",
    ),
    (
        "Danger",
        "Gefahr",
        "Check threats and guards before your company retreats.",
        "Pruefe Gefahr und Wachen vor dem Rueckzug.",
    ),
    (
        "Food plan",
        "Versorgung",
        "Before meals, link homes, a farm and a market by road.",
        "Verbinde Haus, Hof und Markt vor dem ersten Essen.",
    ),
    (
        "Low reserves",
        "Wenig Geld",
        "One week or less at this loss. Check tax and upkeep.",
        "Geld reicht max. 7 Tage. Pruefe Steuern und Kosten.",
    ),
];
pub(super) const FOOD_PLAN: usize = 24;
pub(super) const LOW_RESERVES: usize = 25;
pub(super) const DANGER: usize = 23;
