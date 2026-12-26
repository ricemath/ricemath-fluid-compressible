% Made by r/tools/generate.py. Do not edit.
\name{compression_power}
\alias{compression_power}
\alias{compression_power_f32}
\title{compression power}
\description{Gives the power of a compressor from the work for one mole and the molar flow.}
\usage{
compression_power(work_per_mol, molar_flow)
compression_power_f32(work_per_mol, molar_flow)
}
\arguments{
\item{work_per_mol}{The work for one mole. (J/mol)}
\item{molar_flow}{The molar flow. (mol/s)}
}
\value{One number: the power in watts.}
