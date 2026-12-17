% Made by r/tools/generate.py. Do not edit.
\name{isentropic_pressure_ratio}
\alias{isentropic_pressure_ratio}
\alias{isentropic_pressure_ratio_f32}
\title{isentropic pressure ratio}
\description{Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.}
\usage{
isentropic_pressure_ratio(gamma, mach)
isentropic_pressure_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 0.}
}
\value{The ratio p0/p, the stagnation pressure over the local pressure (no unit).}
