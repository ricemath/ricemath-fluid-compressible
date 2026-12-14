--  Tests of the fixture reader and the replay helper.
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;

package Fixture_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Row_Counts (Object : in out Test);
   procedure Bad_Row (Object : in out Test);
   procedure Numbers (Object : in out Test);
   procedure Replay_Rejects (Object : in out Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Fixture_Tests;
