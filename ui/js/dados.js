// Posições em pixels do mapa de 2048 x 2048. Torres no centro da construção desenhada no mapa.
// nomes: [texto com | nas quebras de linha, centro x, centro y, 1 = compound em destaque]
const MAP_SIZE = 2048;
const MAPS = {
  lawson_delta: { label: "Lawson Delta", file: "img/lawson_delta.webp",
    torres: [[1509.8, 284.4], [334.7, 393.6], [721.6, 369.4], [1117.5, 367.5], [1481.5, 550.9], [290.1, 741.4], [1115.7, 741.7], [483.5, 850.0], [897.0, 851.0], [1330.7, 806.6], [1813.5, 874.5], [435.0, 935.0], [585.5, 1078.0], [981.0, 1167.0], [1892.4, 1307.5], [1590.2, 1463.0], [1011.2, 1586.1], [1537.3, 1665.4], [1944.0, 1709.0], [1354.0, 1850.5], [985.5, 1920.0]],
    presentes: [[936.5, 216.0], [1980.4, 449.2], [573.6, 573.8], [645.9, 1665.3], [1618.1, 1924.6]],
    nomes: [["Blanc|Brinery", 707, 282, 0], ["Godard|Docks", 280, 280, 0], ["Golden|Acres", 1307, 356, 0], ["Salter's|Pork", 1684, 422, 0], ["Lawson|Station", 1011, 530, 1], ["Maw|Battery", 410, 830, 0], ["Arden|Parish", 1534, 839, 0], ["Sweetbell|Flour", 1074, 960, 0], ["Windy|Run", 1832, 1158, 0], ["Nicholls|Prison", 1492, 1283, 1], ["Iron|Works", 326, 1284, 0], ["Fort|Carmick", 730, 1332, 1], ["C&A|Lumber", 1375, 1634, 0], ["Hemlock|and Hide", 1758, 1646, 0], ["Wolfshead|Arsenal", 454, 1705, 0], ["Bradley &|Craven|Brickworks", 910, 1746, 0]] },
  stillwater_bayou: { label: "Stillwater Bayou", file: "img/stillwater_bayou.webp",
    torres: [[779.0, 48.7], [1524.6, 436.2], [1916.6, 471.3], [1432.5, 969.5], [700.5, 1148.7], [1210.0, 1175.5], [308.9, 1245.5], [1631.0, 1241.0], [798.0, 1335.2], [174.6, 1430.6], [410.5, 1389.7], [1452.5, 1425.8], [1721.3, 1401.0], [870.0, 1623.9], [154.3, 1813.9], [1846.9, 1759.8], [1521.6, 1853.5]],
    presentes: [[749.5, 136.3], [1787.9, 725.0], [449.2, 1051.3], [78.8, 1357.6], [1381.6, 1654.1]],
    nomes: [["Reynard|Mill &|Lumber", 692, 290, 0], ["Scupper|Lake", 1764, 284, 0], ["Alain &|Son's Fish", 372, 362, 0], ["Port|Reeker", 1336, 378, 1], ["Darrow|Livestock", 997, 515, 0], ["The|Chapel of|Madonna|Noire", 1854, 747, 0], ["Blanchett|Graves", 516, 754, 1], ["Alice|Farm", 1208, 812, 0], ["Lockbay|Docks", 956, 980, 0], ["Stillwater|Bend", 1612, 1164, 0], ["Healing-|Waters|Church", 1166, 1454, 1], ["Pitching|Crematorium", 754, 1427, 0], ["Cyprus|Huts", 266, 1658, 0], ["Catfish|Grove", 1745, 1694, 0], ["Davant|Ranch", 686, 1878, 0], ["The|Slaughterhouse", 1254, 1926, 0]] },
  desalle: { label: "DeSalle", file: "img/desalle.webp",
    torres: [[720.0, 74.4], [1064.5, 171.6], [1403.0, 197.4], [835.0, 318.5], [1634.4, 646.9], [249.5, 757.5], [1062.3, 785.9], [614.2, 810.1], [1735.5, 1035.0], [1915.0, 987.5], [73.5, 1140.0], [746.5, 1123.0], [639.6, 1353.1], [1902.3, 1378.6], [1448.7, 1503.4], [1539.2, 1724.3], [570.1, 1823.8]],
    presentes: [[546.8, 562.8], [1304.5, 1041.0], [331.4, 1270.7], [1578.4, 1775.0], [78.3, 1998.5]],
    nomes: [["Stanley|Coal|Company", 728, 277, 0], ["Pearl|Plantation", 1700, 312, 0], ["Heritage|Pork", 1298, 315, 0], ["Kingsnake|Mine", 334, 437, 0], ["Weeping|Stone Mill", 975, 700, 1], ["Ash Creek|Lumber", 1509, 776, 0], ["Moses|Poultry", 333, 871, 0], ["Forked|River|Fishery", 1085, 1092, 0], ["Upper|DeSalle", 1751, 1152, 0], ["Seven|Sisters|Estate", 214, 1300, 0], ["Pelican|Island|Prison", 706, 1299, 1], ["First|Testimonial|Church", 1420, 1329, 1], ["Lower|DeSalle", 1802, 1594, 0], ["Fort|Bolden", 397, 1672, 0], ["Reeves|Quarry", 1330, 1715, 0], ["Darin|Shipyard", 892, 1737, 0]] },
  mammons_gulch: { label: "Mammon's Gulch", file: "img/mammons_gulch.webp",
    torres: [[1568.0, 338.0], [224.7, 458.0], [1304.8, 524.2], [1341.0, 846.5], [600.0, 1280.4]],
    presentes: [[1126.8, 352.0], [218.3, 565.6], [381.6, 1043.5], [1116.0, 1275.4], [1819.6, 1566.9]],
    nomes: [["The|Gasworks", 1015, 162, 1], ["Blackthorn|Stockyard", 410, 236, 0], ["Terminus|Railyard", 1776, 260, 0], ["Monteros|Malt", 1124, 566, 0], ["O'Donovan|Stone", 790, 681, 0], ["East|Mountain|Corn", 1570, 736, 0], ["Grizzly|Lodge", 314, 732, 0], ["Split|River Mill", 1309, 962, 0], ["Machine|Gorge", 1858, 1160, 0], ["Deadfall|Timber", 322, 1188, 0], ["La Plata|Mine", 894, 1194, 0], ["Oro Gordo|Mine", 1300, 1386, 0], ["Miner's|Folly", 1822, 1708, 1], ["Preston|Oil", 380, 1727, 1], ["Kingfisher|Foundry", 914, 1762, 0], ["Graystone|Pit", 1442, 1796, 0]] },
};
const ORDER = ["lawson_delta", "stillwater_bayou", "desalle", "mammons_gulch"];
