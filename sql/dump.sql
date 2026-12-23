PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE _sqlx_migrations (
                                  version BIGINT PRIMARY KEY,
                                  description TEXT NOT NULL,
                                  installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
                                  success BOOLEAN NOT NULL,
                                  checksum BLOB NOT NULL,
                                  execution_time BIGINT NOT NULL
);
INSERT INTO _sqlx_migrations VALUES(1,'core','2026-11-15 23:51:04',1,x'f3790a900256a4f0e0c304eed374352f55caaa67e543581d1475c5e9a379220b2ebb4a0b71946b59503b84d0f548bbcb',2281377);
INSERT INTO _sqlx_migrations VALUES(2,'enrichment','2026-11-15 23:51:04',1,x'd6e066b89a687f92f0c007a316fbae2570e2ab306d95d6179a895d5b68f28a691759e88a5dc4122e978355a92c593c8b',1808326);
INSERT INTO _sqlx_migrations VALUES(3,'updated at triggers','2026-12-19 22:38:45',1,x'37a241e86b0072b158772a09b8f14250c86880207eed0a94f7c39778397c3a909252aac880d9b24b163cfeb0d5c97d6d',4165439);
CREATE TABLE albums (
                        id                           INTEGER PRIMARY KEY AUTOINCREMENT,
                        spotify_id                   TEXT NOT NULL UNIQUE,
                        title                        TEXT NOT NULL,
                        album_type                   TEXT NOT NULL,
                        release_date                 TEXT NOT NULL,  -- YYYY, YYYY-MM or YYYY-MM-DD
                        release_date_precision       TEXT NOT NULL,
                        total_tracks                 INTEGER,
                        cover_url                    TEXT,
                        musicbrainz_release_id       TEXT,
                        musicbrainz_release_group_id TEXT,
                        created_at                   TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                        CONSTRAINT chk_album_type CHECK (album_type IN ('album','single','compilation')),
                        CONSTRAINT chk_release_precision CHECK (release_date_precision IN ('year','month','day'))
);
INSERT INTO albums VALUES(1,'19p1OTqlkkkeBfpyJmM1Fm','PURRR','single','2026-07-31','day',NULL,'https://i.scdn.co/image/ab67616d0000b273e9fce045396e926ad41eb804',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(3,'1bzcRLRtGv3n1p5ZxhdCRa','Intelligent Guy (Astronaut Version)','single','2026-05-19','day',NULL,'https://i.scdn.co/image/ab67616d0000b27304caacf801051dc34cef2d2c',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(4,'4S4WHsBRNEIha796lnU8NJ','Burn My Eyes','album','1994-08-08','day',NULL,'https://i.scdn.co/image/ab67616d0000b2737eefd1a87710bf84a7688a2c',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(5,'1xg9CNkTZ6zxN48GxyjANK','Fistful of Metal','album','1984','year',NULL,'https://i.scdn.co/image/ab67616d0000b27368379c48b0e551eff1749dad',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(6,'37812I03ggicgeRTImAJfh','Front by Front','album','1988-10-24','day',NULL,'https://i.scdn.co/image/ab67616d0000b273a933875aaf7e527b45d54bd3',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(7,'28brNPiYdGR5BRUXVgQ0yF','Métamorphose','album','1984-02-04','day',NULL,'https://i.scdn.co/image/ab67616d0000b2738e65918dfca8c8435039ba4b',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(8,'7zIqyMrapcp7QWM12NkjaD','Abigail','album','1987-10-21','day',NULL,'https://i.scdn.co/image/ab67616d0000b273644f8cb3dca356921a3bb4e7',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(9,'6tCOXpiN1FvDBl0eT6WtG3','Wish','album','1992-04-21','day',NULL,'https://i.scdn.co/image/ab67616d0000b273e8d4db5a3db933367e5d6bd0',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(10,'0qJ30kPyjNkKjtV5h0JpHm','Pornography','album','1982-05-03','day',NULL,'https://i.scdn.co/image/ab67616d0000b273bc895ce03f0a5dfd2f1597b5',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(11,'2lrjzHRTMnuEZO00d9JS72','I Saw The TV Glow (Original Motion Picture Score)','album','2024-05-16','day',NULL,'https://i.scdn.co/image/ab67616d0000b273d36b694e12a162fb4d6bc401',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(12,'4V1NcAQego5OzdWMu699EP','Clementine','single','2018-08-11','day',NULL,'https://i.scdn.co/image/ab67616d0000b273d73ea8d6b6d7b67a1acd0f11',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(13,'3ccToA4hdehXm7EQdRm88O','autumn 23','album','2025-03-16','day',NULL,'https://i.scdn.co/image/ab67616d0000b2734738f6b4f62a003a2bdc78a6',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(14,'55RhFRyQFihIyGf61MgcfV','Mellon Collie And The Infinite Sadness (Deluxe Edition)','album','1995','year',NULL,'https://i.scdn.co/image/ab67616d0000b273431ac6e6f393acf475730ec6',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(15,'076AdMrXnszzZc4PLZ5End','Falesia','album','2025-02-21','day',NULL,'https://i.scdn.co/image/ab67616d0000b2732e3947bfd8c7919d43e0b5e4',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(16,'5QZkJ2pYUJ5xtiS4HjISmF','The Path Less Chosen','single','2024-03-06','day',NULL,'https://i.scdn.co/image/ab67616d0000b2735253fd211f8cc2fc24ebe292',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(17,'0dSSZGzoukzrFBnG07J45i','Le Tigre','album','1999-10-26','day',NULL,'https://i.scdn.co/image/ab67616d0000b273be6ad0208cff4aaafd885c37',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(18,'5Zj7tru3L2UjBGVkEs95oa','Candy Punk','single','2026-07-27','day',NULL,'https://i.scdn.co/image/ab67616d0000b273c4d0667e5daa8024d67302bc',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(19,'1doRUIYflhQZyyyWkAtnQ0','In Limerence','album','2024-10-18','day',NULL,'https://i.scdn.co/image/ab67616d0000b273bbb7b80c0da8dc59ab8d59d2',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(20,'1n946mUTkue0VfYuKswhHW','Dead Awake','album','2022-03-11','day',NULL,'https://i.scdn.co/image/ab67616d0000b273a4214764c9f061f7c90acdcc',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(21,'4o6uQssdRbWG4zTJyJdW4d','花鏑[HANAKABURA]','single','2026-07-24','day',NULL,'https://i.scdn.co/image/ab67616d0000b273a6eaa5382ca091ce1f276cd7',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(22,'0FseYxAt4RInhr7QfM492J','I''m Not The One','single','2026-07-24','day',NULL,'https://i.scdn.co/image/ab67616d0000b273baa9d7a745056f15336c1d12',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(23,'0lZCZMdLEOJtSlAiK1yioK','R.A.S.T.A.F.A.R.I./ I Am What I Am','single','2012-10-29','day',NULL,'https://i.scdn.co/image/ab67616d0000b2739e54afb382bc34413c1531d2',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(24,'6W5NAcsq5dV2vMcxPFWXTb','FANDOM','album','2019-10-11','day',NULL,'https://i.scdn.co/image/ab67616d0000b2733cd2ff03a508f5314a626701',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(25,'094LVoZpuHpU0QwZQNmqAc','Push','album','2023-09-15','day',NULL,'https://i.scdn.co/image/ab67616d0000b273856054d52966befd61ef2f81',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(26,'3lvjVyoLwFAoXfQBavWJab','Inzwischen Dazwischen','album','2019-07-12','day',NULL,'https://i.scdn.co/image/ab67616d0000b273c2b3cbbaa36a73ff05beb84f',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(27,'2h0QwgH6vNBvECQEmTxeH8','Shoft Alhala','single','2022-11-17','day',NULL,'https://i.scdn.co/image/ab67616d0000b27326cd753ea6da915e6d045b5d',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(28,'59EQLQsOR7OU4plJsbeJIj','Antifa','single','2025-03-17','day',NULL,'https://i.scdn.co/image/ab67616d0000b2733be25048527a814efc8505b2',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(29,'1xpGyKyV26uPstk1Elgp9Q','Weezer','album','1994-05-10','day',NULL,'https://i.scdn.co/image/ab67616d0000b273345536847e60f622ee0eae96',NULL,NULL,'2026-11-16 17:40:42');
INSERT INTO albums VALUES(30,'5vqBhgj6Aj4PXIRXoGrJWc','Tonight''s Decision','album','1999','year',NULL,'https://i.scdn.co/image/ab67616d0000b2733a020ecb2377680178dde4b6',NULL,NULL,'2026-11-16 17:40:42');
CREATE TABLE artists (
                         id             INTEGER PRIMARY KEY AUTOINCREMENT,
                         spotify_id     TEXT NOT NULL UNIQUE,
                         name           TEXT NOT NULL,
                         musicbrainz_id TEXT,
                         created_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
INSERT INTO artists VALUES(1,'1gSEeFPeDCEMfGWHrvoGdT','catlaine',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(2,'4m7q9onIm2bqhwHy9utqmw','MCR-T',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(9,'62BcWP4fzR8axESibNQEhs','Butthole Surfers',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(11,'0lVlNsuGaOr9vMHCZIAKMt','Machine Head',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(13,'3JysSUOyfVs1UQ0UaESheP','Anthrax',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(15,'2tyMOS8xKREgpEwHnLc6EX','Front 242',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(17,'2mUthKsZa1UWKvbAcJWQ2U','Sortilège',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(19,'5i0ph60TnwTlIGrOZAmcZa','King Diamond',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(21,'7bu3H8JO7d0UbMoVzbo70s','The Cure',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(25,'6lcwlkAjBPSKnFBZjjZFJs','Alex G',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(27,'7s3OoIocX1gTOnEvCg2VV8','McCafferty',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(29,'0QPjlsc4RMdMetPb6wJ9z2','breathingtechniques',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(31,'40Yq4vzPs9VNUrIBG5Jr2i','The Smashing Pumpkins',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(33,'1ytZrZaPw1JzjlpPGRLJDy','Falesia',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(35,'09MlvpGxcuou2OzK2ylYxV','Lain Fallow',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(37,'2n6FviARgtjjimZXu18uRM','Le Tigre',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(39,'4npCpZlreNDaWqAyALlu4K','Coakira',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(41,'3yAYb9TSBzWkEIVKN0Wybb','Black Doldrums',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(45,'0QJjaDqswcLyjDOgcBBf1Z','Broken By The Scream',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(47,'1nyQBzKgZ2hBLr7PnyV7cI','Strawberry Alarm Clock',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(49,'1nLw9CVpFRIjloeNQZteT3','Vibronics',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(50,'4NtCnIBIZcF8gA4R55rrxF','Professa Natti',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(52,'3QaxveoTiMetZCMp1sftiu','Waterparks',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(54,'4ReoJ2faKfdjI0plizlL56','Sextile',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(56,'1gvyKosCIvgxT62u9xnM0d','EZÉ Wendtoin',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(58,'5Hk1jxKs1Qxg8uQY3SrAAv','Vinyl Mode',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(59,'6DutMGme3677e88ZM0THXu','Moayad',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(62,'0RhUzAk0Ma1D7pJbPY1ROt','UNSR',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(63,'3TUnUtE6ZeSBmgSEgyVT2j','Toxyblue',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(66,'3jOstUTkEu2JkjvRdBA5Gu','Weezer',NULL,'2026-11-16 17:40:42');
INSERT INTO artists VALUES(68,'2CWWgbxApjbyByxBBCvGTm','Katatonia',NULL,'2026-11-16 17:40:42');
CREATE TABLE tags (
                      id              INTEGER PRIMARY KEY AUTOINCREMENT,
                      name            TEXT NOT NULL,
                      normalized_name TEXT NOT NULL UNIQUE,
                      category        TEXT,
                      created_at      TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                      updated_at      TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                      CONSTRAINT chk_tag_category CHECK (
                          category IS NULL OR category IN ('genre','mood','era','scene','language','other')
                          )
);
INSERT INTO tags VALUES(1,'g-trance','g-trance',NULL,'2026-11-16 21:13:22','2026-11-16 21:13:22');
INSERT INTO tags VALUES(2,'psychadelic','psychadelic',NULL,'2026-11-16 21:13:22','2026-11-16 21:13:22');
INSERT INTO tags VALUES(3,'rnb-tek','rnb-tek',NULL,'2026-11-16 21:13:22','2026-11-16 21:13:22');
INSERT INTO tags VALUES(4,'g-tek','g-tek',NULL,'2026-11-16 21:13:22','2026-11-16 21:13:22');
INSERT INTO tags VALUES(9,'noise rock','noise rock',NULL,'2026-11-16 21:13:24','2026-11-16 21:13:24');
INSERT INTO tags VALUES(10,'alternative','alternative',NULL,'2026-11-16 21:13:24','2026-11-16 21:13:24');
INSERT INTO tags VALUES(11,'psychedelic','psychedelic',NULL,'2026-11-16 21:13:24','2026-11-16 21:13:24');
INSERT INTO tags VALUES(12,'punk','punk',NULL,'2026-11-16 21:13:24','2026-11-16 21:13:24');
INSERT INTO tags VALUES(13,'rock','rock',NULL,'2026-11-16 21:13:24','2026-11-16 21:13:24');
INSERT INTO tags VALUES(14,'alternative rock','alternative rock',NULL,'2026-11-16 21:13:24','2026-11-16 21:13:24');
INSERT INTO tags VALUES(15,'groove metal','groove metal',NULL,'2026-11-16 21:13:27','2026-11-16 21:13:27');
INSERT INTO tags VALUES(16,'thrash metal','thrash metal',NULL,'2026-11-16 21:13:27','2026-11-16 21:13:27');
INSERT INTO tags VALUES(17,'1994','1994',NULL,'2026-11-16 21:13:27','2026-11-16 21:13:27');
INSERT INTO tags VALUES(18,'heavy metal','heavy metal',NULL,'2026-11-16 21:13:27','2026-11-16 21:13:27');
INSERT INTO tags VALUES(20,'speed metal','speed metal',NULL,'2026-11-16 21:13:28','2026-11-16 21:13:28');
INSERT INTO tags VALUES(21,'1984','1984',NULL,'2026-11-16 21:13:28','2026-11-16 21:13:28');
INSERT INTO tags VALUES(23,'ebm','ebm',NULL,'2026-11-16 21:13:29','2026-11-16 21:13:29');
INSERT INTO tags VALUES(24,'industrial','industrial',NULL,'2026-11-16 21:13:29','2026-11-16 21:13:29');
INSERT INTO tags VALUES(25,'1988','1988',NULL,'2026-11-16 21:13:29','2026-11-16 21:13:29');
INSERT INTO tags VALUES(27,'saint-ciboire','saint-ciboire',NULL,'2026-11-16 21:13:30','2026-11-16 21:13:30');
INSERT INTO tags VALUES(28,'metal','metal',NULL,'2026-11-16 21:13:30','2026-11-16 21:13:30');
INSERT INTO tags VALUES(30,'1987','1987',NULL,'2026-11-16 21:13:31','2026-11-16 21:13:31');
INSERT INTO tags VALUES(31,'concept album','concept album',NULL,'2026-11-16 21:13:31','2026-11-16 21:13:31');
INSERT INTO tags VALUES(32,'pearls from the past','pearls from the past',NULL,'2026-11-16 21:13:31','2026-11-16 21:13:31');
INSERT INTO tags VALUES(33,'new wave','new wave',NULL,'2026-11-16 21:13:32','2026-11-16 21:13:32');
INSERT INTO tags VALUES(34,'80s','80s',NULL,'2026-11-16 21:13:32','2026-11-16 21:13:32');
INSERT INTO tags VALUES(37,'The Cure','the cure',NULL,'2026-11-16 21:13:32','2026-11-16 21:13:32');
INSERT INTO tags VALUES(38,'post-punk','post-punk',NULL,'2026-11-16 21:13:33','2026-11-16 21:13:33');
INSERT INTO tags VALUES(39,'Gothic Rock','gothic rock',NULL,'2026-11-16 21:13:33','2026-11-16 21:13:33');
INSERT INTO tags VALUES(40,'1982','1982',NULL,'2026-11-16 21:13:33','2026-11-16 21:13:33');
INSERT INTO tags VALUES(43,'Gothic','gothic',NULL,'2026-11-16 21:13:33','2026-11-16 21:13:33');
INSERT INTO tags VALUES(44,'2024','2024',NULL,'2026-11-16 21:13:34','2026-11-16 21:13:34');
INSERT INTO tags VALUES(45,'ambient','ambient',NULL,'2026-11-16 21:13:34','2026-11-16 21:13:34');
INSERT INTO tags VALUES(46,'Soundtrack','soundtrack',NULL,'2026-11-16 21:13:34','2026-11-16 21:13:34');
INSERT INTO tags VALUES(47,'dark ambient','dark ambient',NULL,'2026-11-16 21:13:34','2026-11-16 21:13:34');
INSERT INTO tags VALUES(48,'to get','to get',NULL,'2026-11-16 21:13:35','2026-11-16 21:13:35');
INSERT INTO tags VALUES(49,'american','american',NULL,'2026-11-16 21:13:36','2026-11-16 21:13:36');
INSERT INTO tags VALUES(50,'USA','usa',NULL,'2026-11-16 21:13:36','2026-11-16 21:13:36');
INSERT INTO tags VALUES(51,'us','us',NULL,'2026-11-16 21:13:36','2026-11-16 21:13:36');
INSERT INTO tags VALUES(52,'United States','united states',NULL,'2026-11-16 21:13:36','2026-11-16 21:13:36');
INSERT INTO tags VALUES(53,'midwest emo','midwest emo',NULL,'2026-11-16 21:13:36','2026-11-16 21:13:36');
INSERT INTO tags VALUES(56,'dream pop','dream pop',NULL,'2026-11-16 21:13:37','2026-11-16 21:13:37');
INSERT INTO tags VALUES(57,'screamo','screamo',NULL,'2026-11-16 21:13:38','2026-11-16 21:13:38');
INSERT INTO tags VALUES(58,'emo','emo',NULL,'2026-11-16 21:13:38','2026-11-16 21:13:38');
INSERT INTO tags VALUES(59,'post-hardcore','post-hardcore',NULL,'2026-11-16 21:13:38','2026-11-16 21:13:38');
INSERT INTO tags VALUES(60,'riot grrrl','riot grrrl',NULL,'2026-11-16 21:13:41','2026-11-16 21:13:41');
INSERT INTO tags VALUES(61,'indie','indie',NULL,'2026-11-16 21:13:41','2026-11-16 21:13:41');
INSERT INTO tags VALUES(62,'electronic','electronic',NULL,'2026-11-16 21:13:41','2026-11-16 21:13:41');
INSERT INTO tags VALUES(63,'female vocalists','female vocalists',NULL,'2026-11-16 21:13:41','2026-11-16 21:13:41');
INSERT INTO tags VALUES(64,'dance','dance',NULL,'2026-11-16 21:13:41','2026-11-16 21:13:41');
INSERT INTO tags VALUES(65,'Electroclash','electroclash',NULL,'2026-11-16 21:13:41','2026-11-16 21:13:41');
INSERT INTO tags VALUES(66,'speedcore','speedcore',NULL,'2026-11-16 21:13:42','2026-11-16 21:13:42');
INSERT INTO tags VALUES(67,'digital hardcore','digital hardcore',NULL,'2026-11-16 21:13:42','2026-11-16 21:13:42');
INSERT INTO tags VALUES(68,'shoegaze','shoegaze',NULL,'2026-11-16 21:13:44','2026-11-16 21:13:44');
INSERT INTO tags VALUES(69,'Psychedelic Rock','psychedelic rock',NULL,'2026-11-16 21:13:44','2026-11-16 21:13:44');
INSERT INTO tags VALUES(71,'Garage Rock','garage rock',NULL,'2026-11-16 21:13:44','2026-11-16 21:13:44');
INSERT INTO tags VALUES(76,'deathcore','deathcore',NULL,'2026-11-16 21:13:47','2026-11-16 21:13:47');
INSERT INTO tags VALUES(77,'kawaii metal','kawaii metal',NULL,'2026-11-16 21:13:47','2026-11-16 21:13:47');
INSERT INTO tags VALUES(78,'metalcore','metalcore',NULL,'2026-11-16 21:13:47','2026-11-16 21:13:47');
INSERT INTO tags VALUES(80,'j-pop','j-pop',NULL,'2026-11-16 21:13:47','2026-11-16 21:13:47');
INSERT INTO tags VALUES(83,'60s','60s',NULL,'2026-11-16 21:13:48','2026-11-16 21:13:48');
INSERT INTO tags VALUES(84,'classic rock','classic rock',NULL,'2026-11-16 21:13:48','2026-11-16 21:13:48');
INSERT INTO tags VALUES(86,'dub','dub',NULL,'2026-11-16 21:13:50','2026-11-16 21:13:50');
INSERT INTO tags VALUES(87,'reggae','reggae',NULL,'2026-11-16 21:13:50','2026-11-16 21:13:50');
INSERT INTO tags VALUES(88,'electro dub','electro dub',NULL,'2026-11-16 21:13:50','2026-11-16 21:13:50');
INSERT INTO tags VALUES(90,'2019','2019',NULL,'2026-11-16 21:13:51','2026-11-16 21:13:51');
INSERT INTO tags VALUES(91,'pop punk','pop punk',NULL,'2026-11-16 21:13:51','2026-11-16 21:13:51');
INSERT INTO tags VALUES(94,'electropunk','electropunk',NULL,'2026-11-16 21:13:52','2026-11-16 21:13:52');
INSERT INTO tags VALUES(96,'electronica','electronica',NULL,'2026-11-16 21:13:52','2026-11-16 21:13:52');
INSERT INTO tags VALUES(98,'folk','folk',NULL,'2026-11-16 21:13:53','2026-11-16 21:13:53');
INSERT INTO tags VALUES(99,'german','german',NULL,'2026-11-16 21:13:53','2026-11-16 21:13:53');
INSERT INTO tags VALUES(100,'african','african',NULL,'2026-11-16 21:13:53','2026-11-16 21:13:53');
INSERT INTO tags VALUES(101,'world','world',NULL,'2026-11-16 21:13:53','2026-11-16 21:13:53');
INSERT INTO tags VALUES(102,'liedermacher','liedermacher',NULL,'2026-11-16 21:13:53','2026-11-16 21:13:53');
INSERT INTO tags VALUES(103,'traditional','traditional',NULL,'2026-11-16 21:13:53','2026-11-16 21:13:53');
INSERT INTO tags VALUES(104,'singer songwriter','singer songwriter',NULL,'2026-11-16 21:13:53','2026-11-16 21:13:53');
INSERT INTO tags VALUES(105,'House','house',NULL,'2026-11-16 21:13:55','2026-11-16 21:13:55');
INSERT INTO tags VALUES(106,'arab house','arab house',NULL,'2026-11-16 21:13:55','2026-11-16 21:13:55');
INSERT INTO tags VALUES(107,'arabic house','arabic house',NULL,'2026-11-16 21:13:55','2026-11-16 21:13:55');
INSERT INTO tags VALUES(110,'weezer','weezer',NULL,'2026-11-16 21:13:58','2026-11-16 21:13:58');
INSERT INTO tags VALUES(112,'90s','90s',NULL,'2026-11-16 21:13:58','2026-11-16 21:13:58');
INSERT INTO tags VALUES(113,'887 CIMX','887 cimx',NULL,'2026-11-16 21:13:58','2026-11-16 21:13:58');
INSERT INTO tags VALUES(114,'doom metal','doom metal',NULL,'2026-11-16 21:13:59','2026-11-16 21:13:59');
INSERT INTO tags VALUES(115,'Gothic Metal','gothic metal',NULL,'2026-11-16 21:13:59','2026-11-16 21:13:59');
INSERT INTO tags VALUES(116,'depressive rock','depressive rock',NULL,'2026-11-16 21:13:59','2026-11-16 21:13:59');
INSERT INTO tags VALUES(117,'1999','1999',NULL,'2026-11-16 21:13:59','2026-11-16 21:13:59');
INSERT INTO tags VALUES(118,'alternative metal','alternative metal',NULL,'2026-11-16 21:13:59','2026-11-16 21:13:59');
CREATE TABLE tracks (
                        id                       INTEGER PRIMARY KEY AUTOINCREMENT,
                        spotify_id               TEXT NOT NULL UNIQUE,
                        album_id                 INTEGER NOT NULL REFERENCES albums(id) ON DELETE RESTRICT,
                        title                    TEXT NOT NULL,
                        duration_ms              INTEGER NOT NULL,
                        explicit                 INTEGER NOT NULL DEFAULT 0 CHECK (explicit IN (0,1)),
                        isrc                     TEXT,  -- indexed, NOT unique
                        musicbrainz_recording_id TEXT,
                        added_at                 TEXT NOT NULL,  -- ISO 8601 from Spotify
                        active                   INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0,1)),
                        created_at               TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                        updated_at               TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
INSERT INTO tracks VALUES(1,'4gGE56oEvm4d2yY8LAX0Uk',1,'Heart Dignity Matter',105022,0,'DEZC62686390',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(2,'4vLGAzPrbYmPeADoSwfkQU',1,'It‘s Like That',248894,0,'DEZC62686392',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(3,'5Yahflz0je7OMkf0gr2Tck',3,'Intelligent Guy - Astronaut Version',195582,1,'USBT21630138',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(4,'3qHlBxD3acw5nrl7Padt0v',4,'Davidian',296626,0,'NLA329400920',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(5,'77Iw0LG356gd4CF5tCcGNj',5,'Metal Thrashing Mad',162360,0,'USME30900497',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(6,'3iZIki3LcOtyY3Cg5DEllm',6,'Headhunter (V1.0)',302640,0,'BEP010491476',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(7,'7K9HbTNQhpjxdWtAMp9qsa',7,'D''Ailleurs',156106,0,'FRX088470018',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(8,'1nGUPxgKc1wmWfi8OkCCic',8,'Abigail',290693,0,'NLA329780499',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(9,'20CNpCKq1oTdvekXaboyeq',9,'Friday I''m In Love',215160,0,'GBALB9200002',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(10,'3vr6JldGMdW5l018XmLIxF',10,'The Figurehead',374960,0,'GBALB0080022',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(11,'4iPaGTdS63o0ISsCTmChcc',11,'Planetarium (Inside)',275151,0,'QMB622402732',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(12,'4SB2YuQo3L0sRxmYyFQ5vp',12,'Trees II',215001,1,'TCADT1851007',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(13,'4J8nKNLe8mqqrBC4wpxdu9',13,'the thought of getting any older terrifies me',99580,0,'QZTBA2458978',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(14,'5QLHGv0DfpeXLNFo7SFEy1',14,'1979 - Remastered 2012',266200,0,'USVI21200910',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(15,'7CXQddyeML1ZF7WpgJUCdB',15,'Giordano',169406,0,'QZHN92531085',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(16,'5XmDYyuzg8JKVkc4Dgy7Tj',16,'Negative Mirror',190447,0,'QZES82482995',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(17,'5773KSWFzg9kCc8yazjbSt',17,'Deceptacon',184626,1,'TCABE1211301',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(18,'240MeMhf753Lo6IvFFZGgH',18,'Candy Punk',207006,0,'JP92J2602829',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(19,'2LNfmpw0sjvj6clPCUbE9P',19,'Summer Breeze',180139,0,'UKRNU2101012',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(20,'08Ksag8g3DbDsQpczMyHO9',20,'Sad Paradise',169711,0,'UKRNU2100387',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(21,'3DMITLEapNyK21KxQd4QD1',21,'花鏑[HANAKABURA]',268007,0,'USMBR2617337',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(22,'6CL3arZoNA48CyMv5a75Wd',22,'I''m Not The One',280632,0,'QZSUA2101226',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(23,'4z2rFgPXCMPLZ5DXc4XuxY',23,'R.A.S.T.A.F.A.R.I.',216123,0,'GBLJF0504301',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(24,'4ig3DcNoj3UfPdhL2Rw9J1',24,'Turbulent',162577,1,'USHR21912801',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(25,'73q3axNDrfqZOQ12LL1B4a',25,'Lost Myself Again',154666,0,'US5NR2333004',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(26,'4ife3THLfz8pXCgIEghY5o',26,'Kein Mensch ist illegal',229173,0,'DEF981950808',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(27,'5TeRY5V2H5j98TpUoiWQ6B',27,'Shoft Alhala - Extended Mix',430865,0,'USUYG1451665',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(28,'5aMtGAVMFcRtsARuF6RDoN',28,'Antifa',256135,0,'SE5BU2584902',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(29,'5WhtlIoxoZrMmuaWWEQhwV',29,'Undone - The Sweater Song',305533,0,'USGF19962905',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
INSERT INTO tracks VALUES(30,'3SMBtaU8cWxdnwbhgFrdIe',30,'In Death, A Song',291093,0,'GBCQV9900147',NULL,'2026-07-31T22:40:51Z',1,'2026-11-16 17:40:42','2026-11-16 17:40:42');
CREATE TABLE track_artists (
                               track_id  INTEGER NOT NULL REFERENCES tracks(id)  ON DELETE CASCADE,
                               artist_id INTEGER NOT NULL REFERENCES artists(id) ON DELETE RESTRICT,
                               position  INTEGER NOT NULL,  -- 0 = primary artist
                               PRIMARY KEY (track_id, artist_id)
);
INSERT INTO track_artists VALUES(1,1,0);
INSERT INTO track_artists VALUES(1,2,1);
INSERT INTO track_artists VALUES(2,1,0);
INSERT INTO track_artists VALUES(2,2,1);
INSERT INTO track_artists VALUES(3,9,0);
INSERT INTO track_artists VALUES(4,11,0);
INSERT INTO track_artists VALUES(5,13,0);
INSERT INTO track_artists VALUES(6,15,0);
INSERT INTO track_artists VALUES(7,17,0);
INSERT INTO track_artists VALUES(8,19,0);
INSERT INTO track_artists VALUES(9,21,0);
INSERT INTO track_artists VALUES(10,21,0);
INSERT INTO track_artists VALUES(11,25,0);
INSERT INTO track_artists VALUES(12,27,0);
INSERT INTO track_artists VALUES(13,29,0);
INSERT INTO track_artists VALUES(14,31,0);
INSERT INTO track_artists VALUES(15,33,0);
INSERT INTO track_artists VALUES(16,35,0);
INSERT INTO track_artists VALUES(17,37,0);
INSERT INTO track_artists VALUES(18,39,0);
INSERT INTO track_artists VALUES(19,41,0);
INSERT INTO track_artists VALUES(20,41,0);
INSERT INTO track_artists VALUES(21,45,0);
INSERT INTO track_artists VALUES(22,47,0);
INSERT INTO track_artists VALUES(23,49,0);
INSERT INTO track_artists VALUES(23,50,1);
INSERT INTO track_artists VALUES(24,52,0);
INSERT INTO track_artists VALUES(25,54,0);
INSERT INTO track_artists VALUES(26,56,0);
INSERT INTO track_artists VALUES(27,58,0);
INSERT INTO track_artists VALUES(27,59,1);
INSERT INTO track_artists VALUES(28,62,0);
INSERT INTO track_artists VALUES(28,63,1);
INSERT INTO track_artists VALUES(29,66,0);
INSERT INTO track_artists VALUES(30,68,0);
CREATE TABLE album_artists (
                               album_id  INTEGER NOT NULL REFERENCES albums(id)  ON DELETE CASCADE,
                               artist_id INTEGER NOT NULL REFERENCES artists(id) ON DELETE RESTRICT,
                               position  INTEGER NOT NULL,
                               PRIMARY KEY (album_id, artist_id)
);
INSERT INTO album_artists VALUES(1,1,0);
INSERT INTO album_artists VALUES(1,2,1);
INSERT INTO album_artists VALUES(3,9,0);
INSERT INTO album_artists VALUES(4,11,0);
INSERT INTO album_artists VALUES(5,13,0);
INSERT INTO album_artists VALUES(6,15,0);
INSERT INTO album_artists VALUES(7,17,0);
INSERT INTO album_artists VALUES(8,19,0);
INSERT INTO album_artists VALUES(9,21,0);
INSERT INTO album_artists VALUES(10,21,0);
INSERT INTO album_artists VALUES(11,25,0);
INSERT INTO album_artists VALUES(12,27,0);
INSERT INTO album_artists VALUES(13,29,0);
INSERT INTO album_artists VALUES(14,31,0);
INSERT INTO album_artists VALUES(15,33,0);
INSERT INTO album_artists VALUES(16,35,0);
INSERT INTO album_artists VALUES(17,37,0);
INSERT INTO album_artists VALUES(18,39,0);
INSERT INTO album_artists VALUES(19,41,0);
INSERT INTO album_artists VALUES(20,41,0);
INSERT INTO album_artists VALUES(21,45,0);
INSERT INTO album_artists VALUES(22,47,0);
INSERT INTO album_artists VALUES(23,49,0);
INSERT INTO album_artists VALUES(24,52,0);
INSERT INTO album_artists VALUES(25,54,0);
INSERT INTO album_artists VALUES(26,56,0);
INSERT INTO album_artists VALUES(27,58,0);
INSERT INTO album_artists VALUES(27,59,1);
INSERT INTO album_artists VALUES(28,62,0);
INSERT INTO album_artists VALUES(28,63,1);
INSERT INTO album_artists VALUES(29,66,0);
INSERT INTO album_artists VALUES(30,68,0);
CREATE TABLE tag_aliases (
                             alias            TEXT PRIMARY KEY,  -- normalized form
                             canonical_tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE
);
CREATE TABLE track_tags (
                            track_id     INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                            tag_id       INTEGER NOT NULL REFERENCES tags(id)   ON DELETE CASCADE,
                            source       TEXT NOT NULL DEFAULT 'user',   -- user, lastfm, musicbrainz
                            source_level TEXT NOT NULL DEFAULT 'track',
                            score        REAL CHECK (score IS NULL OR (score >= 0 AND score <= 1)),  -- NULL for manual tags
                            PRIMARY KEY (track_id, tag_id, source, source_level),
                            CONSTRAINT chk_source_level CHECK (source_level IN ('track','album','artist'))
);
INSERT INTO track_tags VALUES(1,1,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(1,2,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(1,3,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(1,4,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(2,1,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(2,2,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(2,3,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(2,4,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(3,9,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(3,10,'lastfm','artist',0.138);
INSERT INTO track_tags VALUES(3,11,'lastfm','artist',0.09000000000000001);
INSERT INTO track_tags VALUES(3,12,'lastfm','artist',0.08800000000000001);
INSERT INTO track_tags VALUES(3,13,'lastfm','artist',0.024);
INSERT INTO track_tags VALUES(3,14,'lastfm','artist',0.02);
INSERT INTO track_tags VALUES(4,15,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(4,16,'lastfm','album',0.576);
INSERT INTO track_tags VALUES(4,17,'lastfm','album',0.246);
INSERT INTO track_tags VALUES(4,18,'lastfm','album',0.102);
INSERT INTO track_tags VALUES(5,16,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(5,20,'lastfm','album',0.39);
INSERT INTO track_tags VALUES(5,21,'lastfm','album',0.18);
INSERT INTO track_tags VALUES(5,18,'lastfm','album',0.15);
INSERT INTO track_tags VALUES(6,23,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(6,24,'lastfm','album',0.342);
INSERT INTO track_tags VALUES(6,25,'lastfm','album',0.06);
INSERT INTO track_tags VALUES(7,18,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(7,27,'lastfm','album',0.198);
INSERT INTO track_tags VALUES(7,28,'lastfm','album',0.15);
INSERT INTO track_tags VALUES(8,18,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(8,30,'lastfm','album',0.348);
INSERT INTO track_tags VALUES(8,31,'lastfm','album',0.216);
INSERT INTO track_tags VALUES(8,32,'lastfm','album',0.132);
INSERT INTO track_tags VALUES(9,33,'lastfm','track',1);
INSERT INTO track_tags VALUES(9,34,'lastfm','track',0.95);
INSERT INTO track_tags VALUES(9,10,'lastfm','track',0.47);
INSERT INTO track_tags VALUES(9,13,'lastfm','track',0.4);
INSERT INTO track_tags VALUES(9,37,'lastfm','track',0.13);
INSERT INTO track_tags VALUES(10,38,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(10,39,'lastfm','album',0.504);
INSERT INTO track_tags VALUES(10,40,'lastfm','album',0.228);
INSERT INTO track_tags VALUES(10,34,'lastfm','album',0.132);
INSERT INTO track_tags VALUES(10,33,'lastfm','album',0.06);
INSERT INTO track_tags VALUES(10,43,'lastfm','album',0.06);
INSERT INTO track_tags VALUES(11,44,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(11,45,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(11,46,'lastfm','album',0.096);
INSERT INTO track_tags VALUES(11,47,'lastfm','album',0.096);
INSERT INTO track_tags VALUES(12,48,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(13,49,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(13,50,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(13,51,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(13,52,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(13,53,'lastfm','artist',0.066);
INSERT INTO track_tags VALUES(14,14,'lastfm','track',1);
INSERT INTO track_tags VALUES(14,13,'lastfm','track',0.36);
INSERT INTO track_tags VALUES(14,56,'lastfm','track',0.11);
INSERT INTO track_tags VALUES(15,57,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(15,58,'lastfm','artist',0.05);
INSERT INTO track_tags VALUES(15,59,'lastfm','artist',0.034);
INSERT INTO track_tags VALUES(17,60,'lastfm','track',1);
INSERT INTO track_tags VALUES(17,61,'lastfm','track',0.93);
INSERT INTO track_tags VALUES(17,62,'lastfm','track',0.48);
INSERT INTO track_tags VALUES(17,63,'lastfm','track',0.42);
INSERT INTO track_tags VALUES(17,64,'lastfm','track',0.11);
INSERT INTO track_tags VALUES(17,65,'lastfm','track',0.1);
INSERT INTO track_tags VALUES(18,66,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(18,67,'lastfm','artist',0.04000000000000001);
INSERT INTO track_tags VALUES(19,68,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(19,69,'lastfm','artist',0.102);
INSERT INTO track_tags VALUES(19,38,'lastfm','artist',0.068);
INSERT INTO track_tags VALUES(19,71,'lastfm','artist',0.044);
INSERT INTO track_tags VALUES(20,68,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(20,69,'lastfm','artist',0.102);
INSERT INTO track_tags VALUES(20,38,'lastfm','artist',0.068);
INSERT INTO track_tags VALUES(20,71,'lastfm','artist',0.044);
INSERT INTO track_tags VALUES(21,76,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(21,77,'lastfm','artist',0.164);
INSERT INTO track_tags VALUES(21,78,'lastfm','artist',0.07199999999999999);
INSERT INTO track_tags VALUES(21,28,'lastfm','artist',0.048);
INSERT INTO track_tags VALUES(21,80,'lastfm','artist',0.02);
INSERT INTO track_tags VALUES(22,69,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(22,11,'lastfm','artist',0.164);
INSERT INTO track_tags VALUES(22,83,'lastfm','artist',0.08800000000000001);
INSERT INTO track_tags VALUES(22,84,'lastfm','artist',0.064);
INSERT INTO track_tags VALUES(22,13,'lastfm','artist',0.024);
INSERT INTO track_tags VALUES(23,86,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(23,87,'lastfm','artist',0.098);
INSERT INTO track_tags VALUES(23,88,'lastfm','artist',0.04000000000000001);
INSERT INTO track_tags VALUES(23,62,'lastfm','artist',0.03);
INSERT INTO track_tags VALUES(24,90,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(24,91,'lastfm','album',0.336);
INSERT INTO track_tags VALUES(24,48,'lastfm','album',0.102);
INSERT INTO track_tags VALUES(24,10,'lastfm','album',0.102);
INSERT INTO track_tags VALUES(25,94,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(25,12,'lastfm','album',0.15);
INSERT INTO track_tags VALUES(25,96,'lastfm','album',0.102);
INSERT INTO track_tags VALUES(25,64,'lastfm','album',0.102);
INSERT INTO track_tags VALUES(26,98,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(26,99,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(26,100,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(26,101,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(26,102,'lastfm','artist',0.066);
INSERT INTO track_tags VALUES(26,103,'lastfm','artist',0.066);
INSERT INTO track_tags VALUES(26,104,'lastfm','artist',0.066);
INSERT INTO track_tags VALUES(27,105,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(27,106,'lastfm','artist',0.2);
INSERT INTO track_tags VALUES(27,107,'lastfm','artist',0.132);
INSERT INTO track_tags VALUES(29,14,'lastfm','track',1);
INSERT INTO track_tags VALUES(29,13,'lastfm','track',0.8100000000000001);
INSERT INTO track_tags VALUES(29,110,'lastfm','track',0.49);
INSERT INTO track_tags VALUES(29,10,'lastfm','track',0.41);
INSERT INTO track_tags VALUES(29,112,'lastfm','track',0.21);
INSERT INTO track_tags VALUES(29,113,'lastfm','track',0.13);
INSERT INTO track_tags VALUES(30,114,'lastfm','album',0.6);
INSERT INTO track_tags VALUES(30,115,'lastfm','album',0.516);
INSERT INTO track_tags VALUES(30,116,'lastfm','album',0.324);
INSERT INTO track_tags VALUES(30,117,'lastfm','album',0.252);
INSERT INTO track_tags VALUES(30,118,'lastfm','album',0.06);
CREATE TABLE tag_relationships (
                                   parent_tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
                                   child_tag_id  INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
                                   relationship  TEXT NOT NULL,
                                   PRIMARY KEY (parent_tag_id, child_tag_id, relationship),
                                   CONSTRAINT chk_tag_relationship CHECK (relationship IN ('is_subgenre_of','related_to','implies')),
                                   CONSTRAINT chk_tag_not_self CHECK (parent_tag_id <> child_tag_id)
);
CREATE TABLE raw_metadata (
                              id         INTEGER PRIMARY KEY AUTOINCREMENT,
                              track_id   INTEGER REFERENCES tracks(id) ON DELETE SET NULL,
                              source     TEXT NOT NULL,   -- spotify, musicbrainz, lastfm
                              endpoint   TEXT,
                              cache_key  TEXT NOT NULL,   -- e.g. musicbrainz:isrc:XXXX
                              fetched_at TEXT NOT NULL,
                              data       TEXT NOT NULL    -- raw JSON
);
CREATE TABLE enrichment_status (
                                   track_id        INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                                   source          TEXT NOT NULL,  -- musicbrainz, lastfm, ...
                                   status          TEXT NOT NULL DEFAULT 'pending',
                                   attempts        INTEGER NOT NULL DEFAULT 0,
                                   last_attempt_at TEXT,
                                   retry_after     TEXT,
                                   error_message   TEXT,
                                   PRIMARY KEY (track_id, source),
                                   CONSTRAINT chk_enrich_status CHECK (
                                       status IN ('pending','processing','complete','not_found','retry','failed')
                                       )
);
INSERT INTO enrichment_status VALUES(17,'lastfm','complete',1,'2026-11-16 21:13:41',NULL,NULL);
INSERT INTO enrichment_status VALUES(18,'lastfm','complete',1,'2026-11-16 21:13:42',NULL,NULL);
INSERT INTO enrichment_status VALUES(19,'lastfm','complete',1,'2026-11-16 21:13:44',NULL,NULL);
INSERT INTO enrichment_status VALUES(20,'lastfm','complete',1,'2026-11-16 21:13:45',NULL,NULL);
INSERT INTO enrichment_status VALUES(21,'lastfm','complete',1,'2026-11-16 21:13:47',NULL,NULL);
INSERT INTO enrichment_status VALUES(22,'lastfm','complete',1,'2026-11-16 21:13:48',NULL,NULL);
INSERT INTO enrichment_status VALUES(23,'lastfm','complete',1,'2026-11-16 21:13:50',NULL,NULL);
INSERT INTO enrichment_status VALUES(24,'lastfm','complete',1,'2026-11-16 21:13:51',NULL,NULL);
INSERT INTO enrichment_status VALUES(25,'lastfm','complete',1,'2026-11-16 21:13:52',NULL,NULL);
INSERT INTO enrichment_status VALUES(26,'lastfm','complete',1,'2026-11-16 21:13:53',NULL,NULL);
INSERT INTO enrichment_status VALUES(27,'lastfm','complete',1,'2026-11-16 21:13:55',NULL,NULL);
INSERT INTO enrichment_status VALUES(29,'lastfm','complete',1,'2026-11-16 21:13:58',NULL,NULL);
INSERT INTO enrichment_status VALUES(30,'lastfm','complete',1,'2026-11-16 21:13:59',NULL,NULL);
INSERT INTO enrichment_status VALUES(1,'lastfm','complete',1,'2026-11-17 22:40:16',NULL,NULL);
INSERT INTO enrichment_status VALUES(2,'lastfm','complete',1,'2026-11-17 22:40:16',NULL,NULL);
INSERT INTO enrichment_status VALUES(3,'lastfm','complete',1,'2026-11-17 22:40:16',NULL,NULL);
INSERT INTO enrichment_status VALUES(4,'lastfm','complete',1,'2026-11-17 22:40:16',NULL,NULL);
INSERT INTO enrichment_status VALUES(5,'lastfm','complete',1,'2026-11-17 22:40:16',NULL,NULL);
INSERT INTO enrichment_status VALUES(6,'lastfm','complete',1,'2026-11-17 23:02:17',NULL,NULL);
INSERT INTO enrichment_status VALUES(7,'lastfm','complete',1,'2026-11-17 23:02:17',NULL,NULL);
INSERT INTO enrichment_status VALUES(8,'lastfm','complete',1,'2026-11-17 23:02:17',NULL,NULL);
INSERT INTO enrichment_status VALUES(9,'lastfm','complete',1,'2026-11-17 23:02:17',NULL,NULL);
INSERT INTO enrichment_status VALUES(10,'lastfm','complete',1,'2026-11-17 23:02:18',NULL,NULL);
INSERT INTO enrichment_status VALUES(11,'lastfm','complete',1,'2026-11-17 23:02:18',NULL,NULL);
INSERT INTO enrichment_status VALUES(12,'lastfm','complete',1,'2026-11-17 23:02:18',NULL,NULL);
INSERT INTO enrichment_status VALUES(13,'lastfm','complete',1,'2026-11-17 23:02:18',NULL,NULL);
INSERT INTO enrichment_status VALUES(14,'lastfm','complete',1,'2026-11-17 23:02:18',NULL,NULL);
INSERT INTO enrichment_status VALUES(15,'lastfm','complete',1,'2026-11-17 23:02:18',NULL,NULL);
INSERT INTO enrichment_status VALUES(16,'lastfm','not_found',1,'2026-11-17 23:02:44',NULL,NULL);
INSERT INTO enrichment_status VALUES(28,'lastfm','not_found',1,'2026-11-17 23:02:44',NULL,NULL);
PRAGMA writable_schema=ON;
CREATE TABLE IF NOT EXISTS sqlite_sequence(name,seq);
DELETE FROM sqlite_sequence;
INSERT INTO sqlite_sequence VALUES('albums',6709);
INSERT INTO sqlite_sequence VALUES('tracks',6709);
INSERT INTO sqlite_sequence VALUES('artists',15014);
INSERT INTO sqlite_sequence VALUES('raw_metadata',12727);
INSERT INTO sqlite_sequence VALUES('tags',24906);
CREATE TRIGGER trg_tracks_updated_at
    AFTER UPDATE ON tracks
    FOR EACH ROW
    WHEN NEW.updated_at = OLD.updated_at
BEGIN
    UPDATE tracks
    SET updated_at = strftime('%Y-%m-%d %H:%M:%f', 'now')
    WHERE id = NEW.id;
END;
CREATE TRIGGER trg_tags_updated_at
    AFTER UPDATE ON tags
    FOR EACH ROW
    WHEN NEW.updated_at = OLD.updated_at
BEGIN
    UPDATE tags
    SET updated_at = strftime('%Y-%m-%d %H:%M:%f', 'now')
    WHERE id = NEW.id;
END;
CREATE INDEX idx_albums_title ON albums(title);
CREATE INDEX idx_albums_mb_release ON albums(musicbrainz_release_id);
CREATE INDEX idx_artists_name ON artists(name);
CREATE INDEX idx_artists_mb ON artists(musicbrainz_id);
CREATE INDEX idx_tracks_album ON tracks(album_id);
CREATE INDEX idx_tracks_isrc ON tracks(isrc);
CREATE INDEX idx_tracks_added_at ON tracks(added_at);
CREATE INDEX idx_tracks_mb_recording ON tracks(musicbrainz_recording_id);
CREATE INDEX idx_track_artists_artist ON track_artists(artist_id);
CREATE INDEX idx_album_artists_artist ON album_artists(artist_id);
CREATE INDEX idx_tag_aliases_canonical ON tag_aliases(canonical_tag_id);
CREATE INDEX idx_track_tags_tag ON track_tags(tag_id);
CREATE INDEX idx_tag_relationships_child ON tag_relationships(child_tag_id);
CREATE UNIQUE INDEX uq_raw_metadata_source_key ON raw_metadata(source, cache_key);
CREATE INDEX idx_raw_metadata_track ON raw_metadata(track_id);
CREATE INDEX idx_enrichment_source_status ON enrichment_status(source, status);
PRAGMA writable_schema=OFF;
COMMIT;
