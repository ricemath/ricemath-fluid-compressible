% Made by r/tools/generate.py. Do not edit.
\name{compression_power_mass}
\alias{compression_power_mass}
\alias{compression_power_mass_f32}
\title{compression power mass}
\description{Gives the power of a compressor from the work for one mole, the molar mass and the mass flow.}
\usage{
compression_power_mass(work_per_mol, molar_mass, mass_flow)
compression_power_mass_f32(work_per_mol, molar_mass, mass_flow)
}
\arguments{
\item{work_per_mol}{The work for one mole. (J/mol)}
\item{molar_mass}{The molar mass of the gas. (kg/mol)}
\item{mass_flow}{The mass flow. (kg/s)}
}
\value{One number: the power in watts.}
