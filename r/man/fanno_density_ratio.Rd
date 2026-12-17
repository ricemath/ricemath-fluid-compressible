% Made by r/tools/generate.py. Do not edit.
\name{fanno_density_ratio}
\alias{fanno_density_ratio}
\alias{fanno_density_ratio_f32}
\title{fanno density ratio}
\description{Tells you how the density compares with its value at Mach 1 in a duct with friction.}
\usage{
fanno_density_ratio(gamma, mach)
fanno_density_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.}
}
\value{The ratio rho/rho*, the density over the density at Mach 1 (no unit).}
