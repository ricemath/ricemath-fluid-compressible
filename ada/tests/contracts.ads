with AUnit.Test_Fixtures;

package Contracts is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches_Cargo (Object : in out Test);
   procedure Error_Texts (Object : in out Test);
   procedure Constants_And_Results (Object : in out Test);
end Contracts;
